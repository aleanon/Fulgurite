# Results: the embedded profile

## The thresholds — written 2026-09-05, **before** the measurement

M13/T13.9's gate is that these are recorded first, so the gate can say
no. A profile with no measured footprint is a claim; a footprint
measured against a threshold invented afterwards is worse, because it
can only pass.

The device is T13.0's: Cortex-M4F, `thumbv7em-none-eabihf`, **128 KB
RAM, 512 KB flash**, a 320×240 SPI panel with its own GRAM and no
framebuffer.

| | Threshold | Why that number |
|---|---:|---|
| Framework `.text` | **≤ 46 KB** | **On the `size` profile, since 2026-11-18** (D15, `docs/plan-goal-fixes-d06e7bec.md` §4): 9.0% of flash, and the same headroom over the interactive firmware that the 80 KB ceiling had on Cargo's default release ("The size profile is the gated one" below has the arithmetic). Before it the row read ≤ 80 KB on `release`, 15.6% of flash, **raised from 64 KB (an eighth) by the owner on 2026-09-30** (D5, `docs/plan-iced-roadmap.md`): the interactive firmware stood at 94.5% of 64 KB with 3,614 B left, against roughly 9.8 KB of planned growth (M80–M90). The line the row was written under holds: the app, its face and its data need the rest, and a GUI framework that takes more than a fifth of the part is not an embedded GUI framework. `scripts/check_text.sh` reads this row and fails when its default disagrees. |
| Framework `.bss` + `.data` | **zero symbols**, exemptions named | The framework's *own* statics. **Tightened from "≤ 2 KB" on 2026-09-07**: a bound nothing had approached told nobody anything, and what the number was standing in for is a *shape* — no allocator arena, no lazily-initialised registry, no static caches, nothing claiming RAM before `main`. `scripts/check_bss.sh` checks that, and `scripts/bss.allow` names what is allowed and why. |
| RAM for a 100-node tree | **≤ 24 KB** | T13.0's budget said ~19 KB for state + style + widget structs. 24 KB leaves headroom and still fits with the 8 KB stack in well under half of RAM. |
| RAM, a partial update of the 12-node device tree | **≤ 24 KB** | **Its own row since 2026-12-04** (M96/T96.18, R-j-embedded-6; the owner's Q6): the tree, the session's input and invalidation state, `Streaming<18>` and the line buffer of the fixture's `Partial`, which updates `Device`'s tree. The number is the one M92/T92.43 judged the session against, written before it was measured, when it borrowed the row above; that row's 100-node tree alone fills it, so the one budget was counted twice. Stated for the tree it measures: a 100-node screen updated in part is under neither row (the review estimated about 32 KB, not built). `scripts/check_stack.sh` reads this row, and fails when its node count is not the measured tree's. |
| Stack, actual depth | **≤ 4 KB** | T13.0 measured 256–272 B per level and a real screen at 4–5 deep (~1.6 KB). 4 KB is generous for that and half the 8 KB budgeted. Since M98/T98.24 a level is priced by its shape and child count, swept to depth 16 over twelve shapes ("The stack model per derived type" below; twenty-one series since M100/T100.18, with `Option` and `Either` priced by their own terms): the fixture's tree nested in single-child columns is admitted under this row to depth 11 (a cold frame; 4,280 B by the model at 12, 3,984 measured) and in three-child rows to depth 10, and the device tree's partial update to depth 8 and 7. The one-slope model's "to depth 12" admitted a three-child tree that used 4,424 B at 12 (R-m-embedded-docs-goals-1). |
| `f64` in the frame path | **zero** | The FPU is single-precision, so any `f64` becomes soft-float calls. A symbol count in `scripts/check_text.sh` since M52/T52.2, not prose (R11-F2). |
| The fixture builds and runs | **yes** | The binary answer to "zero allocation, no allocator required". |

Recorded threats to these numbers, so a pass cannot be read as more than
it is: `cargo check` proves none of them — it type-checks and stops, with
no codegen, no link, no `.text`. Section sizes below come from a real
build for the target: under the `size` profile in the headline (the
gated one since D15), and under `cargo build --release` in every dated
section before 2026-11-17, which is why those sections' figures are
about 1.7 times the headline's.

## The headline — the `size` profile, re-measured 2026-11-20 (M92/T92.44)

**This section is the current measurement, and M52's gates cite it
rather than restating it** (`docs/plan-embedded-footprint.md` §0 rule 3).
`scripts/check_text.sh` holds the paint-only `.text` row below to the
linked firmware, and since M96/T96.18 the flash row and every row of the
binaries table under it: it fails when the build differs from one by
more than 1%. This document was caught three times with a headline a milestone
behind the binary (the history is below, dated); the ceiling was gated
and the number beside it was a habit. When a change moves `.text` past
the tolerance, the gate asks for this table to be re-measured and
rewritten in the same commit.

**The gated profile is `size`** (the root manifest's `[profile.size]`:
opt-level "z", fat LTO, one codegen unit, `panic = "abort"`), from M92's
group 1 on. "The size profile is the gated one" below is the decision,
the budget and what each gate reads; the `release` column beside each
figure here is Cargo's default release, which every gate judged through
2026-11-17 and none judges now.

`just firmware-size`: a **linked** `thumbv7em-none-eabihf` binary
(`fixtures/embedded/src/bin/firmware.rs`), one frame of the
fixture with a baked face. Not a board bring-up — no memory map, no
vector table, no peripheral — but a real link, which is the only thing
that produces real sections.

| | Threshold | Measured (`size`, gated) | `release` (recorded, not gated) | |
|---|---:|---:|---:|---|
| `.text` | ≤ 46 KB | **17,404 B** (17.0 KB) | 34,802 B | **pass**, at 36.9% of budget; re-measured 2026-12-10 at M100/T100.2, when `check_text.sh` read 1.01% against its 1% tolerance: `just firmware-delta 689c650f` reads +12 B on every firmware but `firmware_data`, from `63bbf9d4`/`0788cef8`'s R-o-close-8 (a `Button`'s label rect ends at its content box, so its paint reads the right padding); the +162 B from 17,230 to 17,392 came before `689c650f` and is not attributed per commit here. Before that the `release` figure re-measured 2026-12-06 (M98/T98.6, 34,414 B until then; the binaries table below has why); re-measured 2026-12-04 with the binaries table below (M96/T96.18; +56 B over M95 and M96, inside the tolerance, not attributed per commit). It read 17,174 B at M94c's close (`a16b624a`), when `check_text.sh` read 1.15% against its 1% tolerance. The firmware was built at each of M94's 59 commits that touch firmware-reachable code: it read 17,126 B at M64's close (`282f4ac4`), and one M94 commit moved it, `994cfc8e` (+48 B, R-h-widgets-4: a `Button`'s label is measured in the room it is painted in). The +148 B from 16,978 to 17,126 came in M62–M64, each step inside the tolerance, and is not attributed per commit here. The `release` figure is the names build's, held since M96/T96.18 (32,110 B until then). Before that it was 16,978 B, re-measured 2026-11-21 at M92 group 8 (T92.69 to T92.72; "M92 group 8's firmware cost" below has what moved it). It was 17,358 B (`release` 33,482) at M92/T92.96's close, 2026-11-20. It was 17,092 B (`release` 31,770) at the D15 switch, 2026-11-18. The growth is T92.96's: +668 B when a measurer's answers were first held finite (`fbc650a5`), +348 B with those checks out of line (`2ee97456`, K4 below), and 0 B for `TextInput`'s kind once it became a type (`701e84f7`). The `release` figure is T92.44's, taken before the checks moved out of line, and was not re-measured |
| `.bss` + `.data` | zero framework symbols | **1 symbol, 4 B, exempted** | the same | **pass** — the fixture's own `SINK` (`scripts/bss.allow`) |
| `.data` | 0 B | **0 B** in all six binaries | 0 B | **pass**; asserted by `scripts/check_bss.sh` since M52/T52.3 — the interactive and bind-only builds had 4 B, one binding's cache (F-NEW-1) |
| `.rodata` | — | 11,480 B | 13,336 B | of which the baked face is most: 9,010 B of coverage (T13.7) and 95 records of 16 B. The `size` figure is M92/T92.42's ("The baked face draws" below: the record was 24 B and the section 12,236 B); the `release` one is the D15 switch's and was not re-measured |
| Flash image (`.text` + `.rodata` + `.ARM.exidx`) | ≤ 512 KB flash | **28,730 B** (28.1 KB) | 47,090 B | 5.5% of the part; re-measured 2026-12-04 (M96/T96.18, R-j-embedded-3), when `scripts/check_text.sh` began holding this row to the paint-only firmware's own three sections within 1%: it read 29,222 B, which no build's sections summed to (29,308 B at T92.42). `size -A`'s own total, which this row carried until D15 (44,167 B at M82/T82.7, on `release`), also counts `.comment`, `.ARM.attributes` and, in the gates' unstripped `size` build, 30.6 KB of `.debug_*` that never reaches the device |
| RAM, a partial update of the 12-node device tree | ≤ 24 KB | **10,032 B**: tree 3,656 + session 304 + `Streaming<18>` 952 + line buffer 5,120 | the same | **pass**, at 40.8% of its own row; judged by `just stack` under qemu (`fwq`'s `partial: RAM` line), "Partial update, assembled" below |
| RAM, 100 nodes | ≤ 24 KB | **23,992 B** (23.4 KB): a 100-node tree of real widgets, structs 3,992 B + 100 × 200 B of state and style | the same | **pass**, at 97.6% of the row (584 B left); since M95/T95.29 (2026-12-02, R-h-embedded-1, D3) judged on `embedded::FormUi`, nine rows of ten alloc-free controls under one column with one `TextInput<InlineText<64>>`, asserted on the target at compile time (`embedded::sizes::RAM_100`) and printed and judged by `just stack` (`ram:`). Until then the row read 19.5 KB, state + style alone, and held the structs to nothing. `Style` 104 B and `NodeState` 96 B, measured at M63/T63.6 (2026-11-25) and unchanged on the target at M63/T63.3 (2026-11-26), below; a type's size, which no profile moves (a host build with `rich-style` has `Style` 108 B since T63.3, and the host's tree is 4,592 B) |
| Stack | ≤ 4 KB | **1,328 B** a cold frame (model 1,496), 168 B under the per-type model since M98/T98.24 (R-m-embedded-docs-goals-1; "The stack model per derived type" below: the device tree's eight-child column and three-child row are priced by their children now, and its leaves by the largest leaf measured); before it 1,328 B at the one-slope model with 0 B to spare: corrected 2026-12-02 by M95/T95.16 (R-i-embedded-1, the owner's Q3), when `scripts/check_stack.sh` began holding this row to its reading. The frame read 1,328 B since M63 (1,320 → 1,328 at T63.6, below) while this row still said 1,288 B, read at M92/T92.96's close (2026-11-20, not attributed to a commit; 1,232 B before). Bytes are recovered only when a commit needs the room (M85's precedent) | 1,344 B, **16 B over the model** (re-measured 2026-12-04, M96/T96.18, R-j-embedded-1: the model is claimed for `size` only, "The stack, under each" below) | **pass**, measured under qemu by `just stack` since M52/T52.6, on `size` since D15 (2026-11-18), and 8 B more since M92/T92.90, the state `LayoutCx` lends a row bind (1,224 B before it); the `release` figure is M96/T96.18's ("The stack, under each" below; it read 1,296 B at M92/T92.2, 1,216 B at the T85.1 stack fix, 2026-10-06, and 1,408 B before that fix, over the model); dev 6,996 B at M52, recorded not gated — below |
| `f64` in the frame path | zero | **0 soft-f64 symbols**, and 0 float-formatting | the same | in all six binaries (the timer firmware's arithmetic included, since M92/T92.31, and the partial update's since M92/T92.43), counted by `scripts/check_text.sh` (M52/T52.2) in both builds; the only `f64` is `observe`'s accesskit call, which needs `std` |
| Fixture builds and runs | yes | **yes** | yes | links for the target; runs on the host with an aborting allocator |

The binaries a device is, `.text` in bytes, re-measured 2026-11-20 at
M92/T92.44, whose text-field feature takes 2,358 B from
`firmware_interactive` and moves no other ("What a small tree pays
for", below). At M92/T92.43 that morning they read 17,010, 36,812,
19,574, 19,042, 20,802 and 36,978 on `size`; T92.96 then added +668 to
+678 B to each (`fbc650a5`, a measurer held finite in every build) and
+12 to +86 B more (R-g-close-49's field). At M92/T92.90 (2026-11-19)
the first five read 17,128, 36,900, 19,700, 19,102 and 20,784 on
`size`, and 31,830, 64,572, 35,138, 34,026 and 37,442 on `release`.
T92.90 cost each of them 24 to 40 B of `.text` and 32 B of `.rodata` on
`size`: `LayoutCx` carries the state a row bind is lent
(`docs/events-decision.md`), two words set once a frame, and the `()`
it lends when no state is. Before it, at M92/T92.36, they read 17,096,
36,868, 19,676, 19,062 and 20,756. The first four are the D15 switch's figures on `size` (they
read +0, −4, +0 and +4 B at T92.31 and moved back); the fifth is new
since T92.31, where it was 21,060 B with tables of 8 and 32. Three of
the `size` figures are M92/T92.30's: +4, −124 and +4 B on `firmware`,
`firmware_interactive` and `firmware_cascade`, with no source of theirs
changed ("The frame driver, on a firmware", below). The sixth,
`firmware_partial`, is T92.43's ("Partial update, assembled", below).
All six share the one ceiling:

**Re-measured 2026-11-20 at M92/T92.96** (`just firmware-delta cd086b1e`):
+348 B on the first, bind and cascade firmwares, +470 B on the interactive
one and +356 B on the timer's, under K4's 550 B; the `release` column was
not re-measured. The task changed the layout's measurer (`cx::Finite`,
which holds a text measurer's answers finite, R-g-robust-10), the
editing steps and the action set. With `Finite`'s checks inlined at each
call site the interactive firmware read +788 B, over K4, and moving them
out of line took 318 B off it and 320 B off the others; the rest is not
attributed further. T92.43's sixth binary moved +354 B over its own
figure. Against `6e86c7f8`, the commit before T92.43, the five read
+0 to +4 B, so T92.43 moved none of them.

Re-measured 2026-11-21 at M92 group 8's tip; what each of its tasks moved
is "M92 group 8's firmware cost" below.

**Re-measured 2026-12-04 — M96/T96.18 (R-j-embedded-3), and held since.**
The table below sat under a section that calls itself the current
measurement and still carried M92 group 8's figures: `firmware_interactive` read 35,208 B against a linked
36,126 B (+2.6%), and the `release` column was older still (+5.8% to
+10.0%). Only the paint-only row of the headline was held to the build.
`scripts/check_text.sh` now holds every row: each binary's `size` figure
and its `release` (the names build, Cargo's release) within 1%, and its
two percentage and headroom columns to the arithmetic of its figure. What
moved each binary between 2026-11-21 and today is not attributed per
commit (M62 to M96; `just firmware-delta` prints each task's own).

**`firmware_cascade`'s `release` re-recorded 2026-12-05 (M97a batch 2):
37,798 to 38,274 B (+1.26%, past the 1% the check holds).**
`FULGURITE_FIRMWARE_PROFILE=release just firmware-delta`, per commit:
`14c5bbce` (T97.6, the cascade carries `disabled` down,
`style::inherit_disabled`) +176; `d04c86f5` (T97.6, a disabled shadow
fades) +24; `fe5c9081` to `5d0ad3be` (T97.6's `ops::shown` in the
widgets' own colours, and T97.7) +276. The gated `size` figure moved
19,330 to 19,392 B, inside the 1%, and is left as recorded.

**`firmware_interactive`'s `size` re-recorded 2026-12-06 (M98/T98.1):
36,146 to 36,544 B (+1.10%, past the 1%).** `just firmware-delta
1c188726`: T98.1's bound on every ancestor walk in `dispatch_at` at the
open modal's root (`pass::walk_root`; the firmware's `dispatch` passes no
span, and the comparisons stay) +204. The other +194 moved between the
last record and `124ac58e` and is not attributed per commit. The
`release` column, 61,610 B measured, is inside the 1% and is left.

**Three `release` columns and `firmware_timer`'s `size` re-recorded
2026-12-06 (M98/T98.6, R-m-widgets-text-1), each past the 1%.** `just
firmware-delta e75b9c10`: the line-ending predicate
(`fulgurite::text::ends_line`) in `BakedFace::shape` and `BlockMetrics`,
which break at its seven characters where they broke at `'\n'` and at
none, +68 B of `size` on `firmware`, `firmware_bind`, `firmware_cascade`
and `firmware_timer`, +88 on `firmware_interactive`, +60 on
`firmware_partial`; `.rodata` +0 on all seven. `firmware_timer`'s `size`
read 21,190 B (+1.13% over 20,954, the rest of it from before this task
and not attributed per commit). The `release` figures, measured by
`check_text.sh`'s names build: `firmware` 34,414 to 34,826 B (+1.20%),
`firmware_bind` 39,814 to 40,230 B (+1.04%), `firmware_timer` 40,370 to
40,790 B (+1.04%); not measured per commit, so T98.6's share of each is
not separated from the drift since M96/T96.18.

**`firmware_interactive`'s `release` re-recorded 2026-12-08 (M98/T98.6,
R-m-close-4): 61,498 to 62,266 B (+1.25%, past the 1%).**
`FULGURITE_FIRMWARE_PROFILE=release just firmware-delta 7d1e3c36`:
`edit::line_breaks` on `TextInput::set_str` and `insert` (`15f90d3b`)
+380; the other +388 moved before `7d1e3c36` and is not attributed per
commit. Its gated `size` figure moved 36,632 to 36,810 B (+178, `just
firmware-delta 7d1e3c36`), inside the 1% of 36,544, and is left.

**`firmware_partial` re-recorded 2026-12-08 (M98/T98.33, R-m-shell-3,
R-m-gpu-4, R-m-close-7): 38,718 to 39,136 B on `size` (+1.08%, past the
1%), and 70,264 to 70,952 B on `release`.** `just check`'s firmware step
read the row stale. `just firmware-delta` per commit: `8d011bbd` (a
non-finite command draws nothing on a band: `Cmd::refused` in
`Band::render_scene`, `raster::finite_clip` on every clip push) +48, and
`3368f581` (`raster::near` in the band's rounded fill, border and shadow)
+168; the other +202 moved before `486fda35` and is not attributed per
commit. The other five firmwares read +0 for both commits.

**`firmware_interactive`'s `size` re-recorded 2026-12-11 (M100/T100.31,
R-o-platform-2): 36,544 to 36,940 B (+1.08%, past the 1%).** `just
check`'s firmware step read the row stale. `just firmware-delta
626d5fcb`: `6a7fe947` (an input method's cursor carried through
`Composition::Preedit` and `Composition::preedit_caret` into
`TextInput::compose`) +112; T98.6's +178 is recorded above; the other
+106 moved between `7d1e3c36` and `626d5fcb` and is not attributed per
commit. The other six firmwares read +0 for `6a7fe947`, and T100.32
(`7f9a224d`) +0 on all seven. The `release` column, 62,614 B measured,
is inside the 1% and is left.

**`firmware_bind` and `firmware_cascade`'s `size` re-recorded 2026-12-21
(M104/T104.4, #3): 21,882 to 22,130 B (+1.13%) and 19,330 to 19,600 B
(+1.40%), past the 1%.** `just firmware-delta 4fde3ac1` at `33376ef7`
(the toggles stroke their border in their own shape, one out-of-line
`toggle::body`): +88 on `firmware_bind`, +100 on `firmware_cascade`. The
rest, +160 and +170, came before `18b39b1a` inside the tolerance and is
not attributed per commit here. The other firmwares and every `release`
figure are inside the 1% and are left.

| binary | `size` (gated) | of 46 KB | left under 47,104 B | `release` (recorded) |
|---|---:|---:|---:|---:|
| `firmware` | **17,404** | 36.9% | 29,700 | 34,802 |
| `firmware_interactive` | **36,940** | 78.4% | 10,164 | 62,266 |
| `firmware_bind` | **22,130** | 47.0% | 24,974 | 40,230 |
| `firmware_cascade` | **19,600** | 41.6% | 27,504 | 38,274 |
| `firmware_timer` | **21,190** | 45.0% | 25,914 | 40,790 |
| `firmware_partial` | **39,136** | 83.1% | 7,968 | 70,952 |

### `node_count` in every build — M92/T92.23 (2026-11-19)

`Node::node_count` was on the trait only under the core's `observe`, so
a hand-written `impl Node` that left `node_count!()` out built until
something in its graph turned the agent on (R-g-feat-4). It is required
in every build now, which puts one more entry in every `dyn Node` vtable
of a firmware that never calls it. The stop was K4, and the fallback an
associated const; it was not needed.

`just firmware-delta` against the task's parent, `size` on both sides,
with the whole task applied (the method, the public gating macros, the
widgets' names as `SpokenName`, six `#[non_exhaustive]` enums):

| binary | `.text` | `.rodata` | bound |
|---|---:|---:|---:|
| `firmware` | +0 | +0 | |
| `firmware_interactive` | **+40** (36,866 → 36,906) | +44 | 550 (K4) |
| `firmware_bind` | +0 | +0 | |
| `firmware_cascade` | +0 | +0 | |
| `firmware_timer` | +0 | +0 | |

Only the interactive firmware coerces widgets to `dyn Node` (dispatch
walks `node(i)`), so only it has vtables to grow. The 44 B of `.rodata`
is what eleven 4 B slots come to; the vtables were not counted, and the
`.text` is the bodies the linker did not fold. The method alone and the whole task read the same figures, so
the widgets' accessible names cost a firmware nothing: `SpokenName` is
zero-sized without the core's `a11y`, as the `cfg`-gated field it
replaced was absent.

A release window pays less: `examples/minimal`, built at the task's
parent and after it, reads 2,485,670 B and 2,485,702 B of `.text`,
**+32 B**. The six `#[non_exhaustive]` enums and `Event` read +0 there.

### Capacities are the application's — M92/T92.36 (2026-11-18)

The outbox, the timer table and the subscription set were 32, 8 and 16
entries for every application, constants in the core (theme 6 of
`docs/results-review-d06e7bec.md`). T92.31 moved the first two below
`std` as they were, so a firmware with one timer held all of it. They
are `Outbox<N>`, `Timers<N>` and `Subs<N>` now, with no default, and
the `App` hooks hand each out with its length erased, so no code that
fires, drains or counts a table names a capacity or is compiled once
per size.

**RAM: 1,120 B of tables became 168 B** for the fixture's one-timer
application. On the target, as `fwq` prints them: `Timers<8>` 336 B and
`Outbox<32>` 784 B before; `Timers<1>` 56 B and `Outbox<4>` 112 B now.
A timer slot is 40 B and a request 24 B. The tables live in the
application, so this is stack or static RAM wherever the application
is; `.bss` stays at zero framework symbols either way.

**Stack, measured under qemu** (`just stack`). `fwq` runs the timer
session on two applications that differ only in the timer table, one
slot against eight, each whole on the measured stack with its state and
style arrays:

| | application | whole session peak |
|---|---:|---:|
| `Timers<1>` | 1,464 B | **5,208 B** |
| `Timers<8>` | 1,744 B | 5,408 B |
| difference | 280 B, seven slots | **200 B** |

The recipe holds the size difference at exactly seven slots and the
one-slot peak lower; the 200 B is printed, not bounded. It is 80 B
short of the table because the two sessions are two monomorphisations
laid out separately: with both tables at one slot the same pair reads
5,208 B and 5,128 B, 80 B apart with nothing to explain it. **The first
measurement read the other way**, 7,276 B against 5,888 B, because the
applications were built by a constructor that returns by value and one
of the two kept a temporary copy of itself (1,464 B) on the stack; `fwq`
builds them with `Default` for that reason. A capacity is 40 B a slot;
how an application is constructed is worth thirty-six of them.

The session's own calls use 1,408 B on `size`, where T92.31's read
1,304 B: the session is generic over the application now and reads the
refusal counters at its end. Every other `stack:` line and the sweep are
unchanged.

**Flash**: `just firmware-delta d7b555e9`, `.text` on `size`:
`firmware` +0, `firmware_interactive` +4, `firmware_bind` +0,
`firmware_cascade` −4, and `firmware_timer` **−304** (21,060 → 20,756),
for a table of one and a queue of four where the code was written for
eight and thirty-two.

**A full table refuses and counts.** One slot refuses a second timer
and says so (`fixtures/embedded/tests/timer.rs`, on the `no_std` core:
"refused 1 (bound 1)"; with the table overwriting its last slot
instead, 0). `fulgurite::deferred::refusals` reads all the counters in
one call; the `std` host keeps the reading and the agent publishes it
(`docs/results-tasks.md`, M92/T92.36).

**Two more, 2026-11-19 (M92/T92.91, R-g-close-20).** The request queue
was a constant 8 in the core, and the input queue's capacity defaulted
to 64 where it was not written:

- `Requests<N>` takes its capacity as the deferred tables do, with no
  default, and `App::requests` hands out the erased `AnyRequests`. What
  it refuses is the fifth count in `deferred::refusals`, and
  `requests_refused` in the agent's `app.diagnostics`: a third request
  into `Requests<2>` reads 1
  (`crates/fulgurite-shell/tests/capacities.rs`; 0 with the count not
  read). The host's take allocates what was queued, once, and nothing
  for an empty queue, as before.
- `InputQueue<CAP>` has no default: every queue's capacity is written.
- ~~**Open: the `std` host's own input queue is still 64**, in
  `HostDriver`.~~ **Closed 2026-11-19 (M92/T92.99).** The route this
  entry named, a const parameter on `Host`, `Local`, `Live`, the saver
  and `Program`, was not taken: `Host`'s other parameters have defaults,
  so a const after them needs one too, and a defaulted capacity is what
  the rule forbids. The queue's *storage* became the parameter instead.
  `fulgurite::InputRing<S>` is the ring over its slots, written once;
  `InputQueue<CAP>` is that ring over an inline array, which is every
  device's and every test's; the `std` host holds one over a `Vec`,
  sized by `Program::input_queue` or `Host::set_input_capacity`, 64
  where neither is called. `Driver`'s last parameter is the slots
  (`[Event; 8]` on the firmware fixtures, where it was `8`).

  A burst of 200 key presses between two pumps loses 136 at the unset
  64, none at `input_queue(256)` and 184 at `input_queue(16)`
  (`crates/fulgurite-shell/tests/input_capacity.rs`). The agent fed a
  burst 32 events at a time, half of the constant; it asks the host's
  capacity now (a required `AgentHost::input_capacity`), and 100
  characters typed into a queue of 16 all land, where 52 did with the
  chunk left at 32 (`tests/agent_paste.rs`).

  What it cost: `just firmware-delta d5688e59` reads +0 B of `.text` and
  `.rodata` on all five firmwares (an array's length folds, so the
  device's ring is the code it was), and `just stack` is unchanged. The
  frame arm, eight interleaved runs a side against the parent under the
  bench lock at a one-minute load of 4.1 to 3.6 (not the quiet machine
  §1 asks for; the lock's own bound is 8):

  | row | parent, min / median / max (µs) | with the change |
  |---|---|---|
  | `idle (floor)` | 51.9 / 56.1 / 57.9 | 51.6 / 53.0 / 57.6 |
  | `ALL rows: +paint` | 1236.7 / 1246.8 / 1308.2 | 1183.4 / 1242.2 / 1256.4 |
  | `+render (damage)` | 68.0 / 69.7 / 72.4 | 67.9 / 71.6 / 71.8 |

  No row is above its parent's spread. `pump: idle`, which K3 does not
  name, read 4.2 / 4.5 / 4.7 against 4.3 / 4.7 / 4.9.

**The widgets that hold entries, 2026-11-19 (M92/T92.92, R-g-api-4,
R-g-widgets-4).** Six widgets kept their entries in arrays sized by a
module constant, and dropped the excess without a word: a pick list of
20 options counted 16, a tree of 40 branches 32, a strip of 12 items 8
and a series of 100 points 32. The capacity is a const parameter of
each type now, with no default, and the entries' storage is the
`TextStorage` a `Label` takes:

| widget | was | is |
|---|---|---|
| `Strip` (`Tabs`, `BottomNav`, `NavigationRail`) | 8 `&'static str` | `Tabs<N, S>` |
| `OptionList`, `Chooser` (`PickList`, `Combobox`, `Menu`) | 16 `&'static str` | `PickList<N, S>` |
| `Tree`, `Branch` | 32 `&'static str` | `Tree<N, S>` |
| `Pad`, `Picker` (`FilePicker`) | 64 `&'static str`, in every kind | `FilePicker<N, S>`; 0 in the other three kinds |
| `DataGrid`'s headings | 8 `&'static str` | a third parameter, and a storage |
| `Series`, `Chart` (`BarChart`, `LineChart`, `PieChart`) | 32 `f32` | `BarChart<N>` |

- **Counted.** Each keeps the first `N` it is handed and counts the
  rest (`dropped()`), and publishes the count through `NodeStats`, which
  the agent's audit reads every frame: lint `W1013`, with the count and
  the capacity. Five entries into a capacity of two is one finding per
  widget, six in all, each "3 of 2", and two into two is none
  (`crates/fulgurite-agent/tests/lint.rs`). With the audit not asking it
  reads 0 of 6; with the fill not counting, the setup's `(3, 3, 3, 3, 3,
  3)` reads `(0, 0, 0, 0, 3, 0)`; with the option list not publishing, 5
  of 6. `Host::refusals` does not carry it: that reading is the
  application's deferred tables, and a widget's count is asked of the
  node.
- **Data.** A file picker over names read from a directory did not
  compile (E0597: the names had to be borrowed for `'static`). With
  `String` storage it owns them
  (`crates/fulgurite-widgets/tests/pick.rs`), and so do a combobox, a
  tree and a strip; `set_options`, `set_rows`, `set_files`, `set_items`
  and `set_columns` replace what is held.
- **What a capacity weighs**, on the host
  (`crates/fulgurite-widgets/tests/widgets.rs`, which prints these and
  holds only that the smaller capacity is the smaller widget):

  | the showcase's widget | bytes | at the old constant |
  |---|---:|---:|
  | `Tabs<4>` | 120 | 200 |
  | `PickList<6>` | 504 | 672 |
  | `Tree<7>` | 240 | 872 |
  | `ColorPicker` | 168 | 1,192 |
  | `FilePicker<8>` | 296 | 1,192 |
  | `BarChart<10>` | 128 | 216 |

  A colour, date or time picker carried 64 empty file names, 1,024 B.
- **The firmware.** No firmware fixture links any of the six, so `just
  firmware-delta` reads 0 B on every tier, and the strip and the chart,
  the two on the tier with no allocator, keep their arrays.
- **A chooser's and a picker's tables do not depend on the capacity**,
  so they are read off the empty instantiation and every `N` publishes
  the same one through `Fitted`.

**The event stayed 16 B with a second scroll axis, 2026-11-19
(M92/T92.93, R-g-trait-11).** `Scroll { x, y, dy }` is the variant that
sets `Event`'s size, so the horizontal delta the plan added as an `f32`
read 20 B against the bound of 16, and would have made `InputQueue<64>`
1,304 B where it is 1,048. It is a `Pan` instead, sixteenths of a
logical pixel in an `i16`, which sits in the padding beside the tag:
16 B, 1,048 B (`crates/fulgurite/tests/modifiers.rs` prints both beside
their bounds). `just firmware-delta` reads +0 B on all five firmwares,
the one that links a `ScrollView` at its root included in `just
firmware`'s wrapper gate, unchanged.

### The frame driver, on a firmware — M92/T92.30 (2026-11-18)

**Decided against: no firmware runs on the frame driver.** T92.30
(`docs/plan-goal-fixes-d06e7bec.md`) built the driver
`docs/seams-decision.md` §1 designs, `fulgurite::driver::Driver`, and
ported the interactive firmware's session onto it as a twin binary
beside a hand-assembled one, under a kill rule written before the
build: the driver twin's `.text` may exceed the completed
hand-assembled twin's by at most K4 (550 B, on `size`), and `just stack`
must pass without refitting `STACK_BASE_BYTES`. **Both clauses fired.**
The firmwares keep their own loops, R-g-emb-5 closes as decided
against, and the driver stays in the core for the hosts that can afford
it: the `std` host runs on it (T92.34).

**The twins do the same work.** `firmware_twin_hand` and
`firmware_twin_driver` (`fixtures/embedded/src/bin/`) run one session on
`Device`: a first frame, then a press on `inc`, a press that focuses
`field`, a typed character and the bound update. The hand twin is
`firmware_interactive`'s loop completed with what a correct frame has
and that loop omits: a tick, focus moved by a press and published, the
overlay settle, the scale wrapper and the focus ring. It writes nothing
the script cannot reach (no touch, no wheel, no hover clock), which is
what hand assembly is for. `fixtures/embedded/tests/driver.rs` holds
the two folds equal: 35 commands, the same stream, the same marks.

| | `.text`, `size` | |
|---|---:|---|
| `firmware_interactive`, as it ships | 36,868 | the loop that omits those steps |
| `firmware_twin_hand` | 40,028 | +3,160: the steps, written out |
| `firmware_twin_driver` | **44,068** | **+4,040 over the hand twin; the bound is 550** |

**Where the 4,040 B is**, by building the driver twin with parts of the
driver removed (each a temporary edit, measured and reverted):

| | bytes | |
|---|---:|---|
| `Recording` between the scale wrapper and the sink | 1,446 | the driver always paints `Scaled(Recording(sink, retain))`. This twin retains nothing (`Rebuild`, whose `observe` is empty), and the hashing is linked all the same: by a symbol diff, `Recording`'s `path`, `gradient`, `glass`, `line` and text methods, `hash_bytes` and `PathEl::points`, each reached through the painter's vtable, which the linker cannot prune |
| the touch promotion, and the wheel-end, hover-intent and long-press clocks | 1,052 | steps this device's script never reaches, and a sequencer cannot leave out: the events are data in a queue, so nothing shows the compiler that no touch arrives |
| the rest: the queue, the driver's state, the marks for a split or unsplit application, the idle skip, the overlay-focus settle | 1,542 | the order itself, generic where the hand loop is written for one tree |

So the smallest of those three, alone, is 2.8 times the bound. Making
the first two optional (a retention that says it observes nothing; a
gesture parameter) would leave 1,542 B, still over, and each is a step
a host could then omit, which is the defect the driver exists to end.

**The stack clause fired too.** `fwq` under qemu, on `size`: a cold
frame of `Device` is **1,480 B** through the driver against **1,224 B**
by hand, 256 B more and 152 B over the model (`stack_bytes(3)` =
1,328). `just stack` prints the pair as a record and gates the
hand-assembled frame, as before. The sweep's four lines did not move
(1,184, 1,472, 1,760 and 1,984 B at depths 3 to 6).

**What the driver does on the device, and is held to.** `fwq` also runs
the gate's session (`embedded::deck_session`: eight steps over a tree
with a switch, an editable field, a bound label, a timer and a modal
popup) through the driver on the target's arithmetic, and
`scripts/check_stack.sh` holds its line equal to the one the fixture's
host build prints from the same `no_std` core: "session fold
0x86b9f40e43166a8b, frames 9, commands 117, handled 6 of 6 (bound 6)".
The comparison is with that build and not with a `std` one, whose
square root may be the standard library's.

**The decision is re-checked, not remembered.** `just driver-twins`
(`scripts/driver_twins.sh`, run by `just firmware`) rebuilds the twins,
requires their folds equal and the driver's code present in one and
absent from the other, prints the difference beside the bound, and
**fails if the difference comes within it**: then the reason no
firmware runs on the driver is gone and R-g-emb-5 should be reopened.
With the bound overridden to 5,000 it fails by name.

**The firmwares the gates judge did not change.** No source of theirs
did, and `just firmware-delta c2db6a91` reads `firmware` +4,
`firmware_interactive` −124, `firmware_bind` +0 and `firmware_cascade`
+4 B of `.text`: the optimiser's, from one more module in the core and
more functions in the fixture's unit. `firmware_timer` is 20,756 B, as
it was.

**R-g-close-25, the gesture steps behind a capability: measured, not
shipped — M102/T102.8 (2026-12-15).** The lever above was built as a
prototype and priced under K102.3 (`docs/plan-cleanup-m102.md`): no
firmware may grow, and `firmware_interactive` must shrink by at least
800 B. The prototype was a `gestures` cargo feature on the core that
`std` implies, so every host keeps the steps, with the driver's touch
promotion, long-press feed and tick, wheel-end and hover-intent arming,
their two clocks and their three deadline folds under
`cfg!(feature = "gestures")`; the fixture builds the core without `std`,
so every firmware went without them. Measured at `a370f400`, on `size`:

| | before | with the steps left out | |
|---|---:|---:|---|
| `firmware`, `_interactive`, `_bind`, `_cascade`, `_timer`, `_partial`, `firmware_data` | | | **+0 B** each, `.text` and `.rodata` (`just firmware-delta a370f400 print`) |
| `firmware_interactive` | 36,940 | 36,940 | **+0 B; K102.3 wants −800** |
| `firmware_twin_driver` | 48,080 | 47,104 | −976 B (`just driver-twins`; T92.30 read 1,052 at its own commit) |

**K102.3 fired, and could not have held**: no gated firmware runs on the
driver (the decision above), so no gated binary links a gesture step to
leave out. The capability works where the driver is, −976 B on the
twin, and the twin is still 4,626 B over hand assembly against K4's 550,
so it reopens nothing. Nothing shipped; R-g-close-25 is `measured`. It
is the lever again only if a firmware moves onto the driver.

### The device canvas — M92/T92.41 (2026-11-19)

`fulgurite-device` is a painter into rows a firmware lends
(`docs/seams-decision.md` §6). The fixture paints its interactive tree
through it into an 8-row line buffer of RGB565 (5,120 B, the caller's),
thirty bands for the 320 by 240 panel, on the host and in `fwq` under
qemu. At T92.41 text was not drawn: the band was given a painter that
places nothing. T92.42 draws it ("The baked face draws", below), and the
table here is the frame of shapes as it was measured then.

| | under qemu, `size` | on the host |
|---|---|---|
| fold of every pixel sent | `0x3bb6533d6c7748f1` | `0x3bb6533d6c7748f1` |
| pixels sent | 76,800 | 76,800 |
| pixels that are not the page | 4,642 | 4,642 |
| commands the canvas did not carry | 0 | 0 |

`just stack` holds the two lines equal, and that the panel was sent
whole with ink in it. The canvas takes the core's square root on a host
as on the device, which is why a host run is the device's pixels. A
device-only change of the page colour reads "the device canvas's pixels
differ between the device and the host build" there; a first injection
that changed red by one level of 255 did not, because RGB565 cannot
tell 254 from 255.

**Stack.** One band's paint walk uses **1,104 B** on the gated `size`
profile, against 1,264 B for the hand-assembled cold frame beside it
(layout and paint into the checksum) and the 4,096 B budget; the dev
profile reads 2,472 B, a record. The line buffer is outside the measure:
it is the firmware's RAM, not the walk's stack. `just stack` judges the
line with the others.

**Flash.** In `fwq` the crate's own symbols are 21 and 3,058 B on
`size`, a floor, since LTO inlines the kernels into them. The `release`
names build links 32 symbols and 17,352 B, which is two copies of 16
symbols and 8,676 B: without LTO the fixture's library and `fwq` each
instantiate the generic walk. That is rects, rounded rects, borders and
clips for one format with a painter that places nothing. T92.43 links the canvas into a gated firmware and prices
it there.

**The firmwares the gates judge did not change.** No source of theirs
did, and `just firmware-delta 087cb81b` reads `firmware` −50,
`firmware_interactive` +10 (bound 550), `firmware_bind` +0,
`firmware_cascade` −4 and `firmware_timer` −4 B of `.text`, and −4 B of
`.rodata` on each: the optimiser's, from one more module in the core and
more functions in the fixture's unit. None of them names the device
crate, and none links a symbol of it.

### The baked face draws — M92/T92.42 (2026-11-20)

`BakedFace::place` is the face's own placer, in the core: it breaks
lines by calling the measurer's `shape` and hands each inked glyph to a
closure, keeping nothing. `Band::baked` blends each one from the face's
coverage as it arrives (`docs/seams-decision.md` §6, "Built — T92.42").

**On the target.** `fwq` under qemu paints the fixture's interactive
tree with its labels, thirty bands of RGB565, and `just stack` holds its
line equal to the host's and its text count above 0:

| | under qemu, `size` | on the host |
|---|---|---|
| fold of every pixel sent | `0x5287b2e4cbc8cbbb` | `0x5287b2e4cbc8cbbb` |
| pixels that are not the page | 5,162 | 5,162 |
| of them, inked only by the labels | 520 | 520 |
| commands the canvas did not carry | 0 | 0 |

The label count is the frame's ink less the same frame's with no text
painter, so a label over a control's own fill is not in it. With
`Band::run_baked` returning before it places, the host test reads "only
0 px of the frame are the labels'".

**Stack.** One band's walk is **1,248 B** on `size` with the labels
drawn, against 1,104 B when no text was (above). The 144 B are the
placer, the shaper under it and the blit; the sixteen-placement copy a
band makes for any other painter (384 B) is in a function of its own
that a baked band does not call.

**Flash, in `fwq`** (not a gated binary): `.text` 102,072 B to
103,664 B, **+1,592 B** for the placer, the scaled blit and the packed
sample, on `size`. T92.43 links them into a gated firmware.

**The glyph record is 16 B, from 24** (R-g-emb-10). The bearings are
`i8` beside the two `u8` sizes; they were `i32`. The arm is `.rodata` by
`size -A`, before and after, on `size` (`just firmware-delta 9dde0daa`);
a section's size has no spread, so the default kill reads on the
difference alone:

| binary | `.rodata` before | after | | `.text` |
|---|---:|---:|---:|---:|
| `firmware` | 12,236 | 11,480 | −756 | −8 |
| `firmware_interactive` | 17,056 | 16,300 | −756 | −8 (K4 bound 550) |
| `firmware_bind` | 12,908 | 12,156 | −752 | −8 |
| `firmware_cascade` | 13,044 | 12,292 | −752 | −8 |
| `firmware_timer` | 12,488 | 11,736 | −752 | −8 |

95 records of 8 B is 760; the face's new depth byte and alignment take
back 4 or 8. **Not taken: 12 B**, with the advance as fixed point and
the character as `u16`. The advance is compared bit for bit with the
rasteriser's by T13.7's gate, and a fixed-point one moves every measured
width of a face whose advances are not on its grid; it would save a
further 380 B.

**Depth below 8 bits a pixel** (R-g-text-11). The plan's rule: a packed
blob breaks T13.7's byte comparison, so it is decided against unless the
arm shows more than K4 (550 B). It shows more. The same face, the
blob's bytes at each depth (`fixtures/embedded/tests/baked_face.rs`
prints them, and holds every sample of every glyph to the live render
quantised to that depth):

| bits a pixel | coverage | less than 8 bpp |
|---:|---:|---:|
| 8 | 9,010 B | |
| 4 | 4,770 B | 4,240 B |
| 2 | 2,635 B | 6,375 B |
| 1 | 1,676 B | 7,334 B |

So depth is the face's field (`BakedFace::bpp`) and the baker's flag,
and a device chooses. **The fixture's face stays at 8**, which is what
keeps T13.7's comparison byte for byte, so no gated firmware above is
smaller for this: the figures are what a device that bakes at 4 saves.
Rows start on a byte, which is why 4 bits is 4,770 B and not 4,505.

**A size the face was not baked at** is the baked bitmap scaled to the
nearest source pixel (`BakedFace::sample_scaled`), the measurer scaling
its advances as it always did. The fixture's title is 18 px on a 16 px
face: laid out 97 by 21, its glyph boxes reach 0 px past that box and
0 px are inked outside it (bound 0 each), 654 px inside; at 12 px, 65 by
14, 0 and 0, 336 inside. A painter that does not scale fails by name at
18 ("the title was drawn at the baked size") and, past that assertion,
at 12 (1 px past the box, 25 px outside).

**The same pixels as the desktop.** The shell's canvas over a
`TextPaint` of the face, a band over that same `TextPaint`, and
`Band::baked` draw one frame of text at the baked size, above it, below
it and wrapped, at a pitch, translucent and clipped: **0 px** apart, at
8 bits a pixel (2,617 px of text) and at 4 (2,456), in
`crates/fulgurite-device/tests/parity.rs`. With the band sampling
unscaled, 1,413 px differ.

### Partial update, assembled — M92/T92.43 (2026-11-20)

**The mechanism a bus-limited panel needs runs on the device now, in a
gated firmware.** Retention was built for this device class
(M13/T13.8: damage is worth most where the cost is the SPI bus), and
until T92.43 no firmware linked `Recording`, `Streaming` or the device
canvas: by `nm` on the names build, 0 symbols of each in all five gated
binaries (R-g-emb-4), and none painted under the scale wrapper either
(R-g-close-16). `firmware_partial` links all three, and
`scripts/check_text.sh` refuses to read its `.text` unless they are
(24 `Recording`, 4 `Diffing` and 17 `Band` symbols; the plant
`text-partial-no-retention` replaces its session with one full repaint
and goes red by name).

**What it does** (`fixtures/embedded/src/lib.rs`, `Partial`). The
interactive tree (the paint-only firmware's plus one bound label, whose
field is the caret) is laid out by the baked face and walked **twice**,
because damage is known only when `Retention::finish` closes a frame and
`pass::paint` takes no region: once into a painter that draws nothing,
under `Scaled(Recording(_, Streaming<18>))`, and then once per 8-row
band of each damaged region into a line buffer of RGB565, limited to the
region (`Band::within`), cleared to the page and painted under the same
scale wrapper. Only those rows are sent. The panel's memory is its own,
so it is a buffer one present old, always. The session is four steps;
under qemu on `size`, and the same five lines from the host build of the
same `no_std` crates (`just stack` holds them equal), at T92.43 (the
caret's row is a tenth of this since T92.66, below):

| step | damage | bands | px sent of 76,800 | commands |
|---|---|---:|---:|---:|
| first frame | all | 30 | 76,800 | 17 |
| the bound label, 0 to 1 | one region | 3 | **209** (0.27%) | 17 |
| the caret shown | **all** | 30 | 76,800 | 18 |
| nothing changed | none | 0 | 0 | 18 |

Fold of every row sent `0x20e4c1d726dae90e`; the last frame painted
whole, 30 bands and 76,800 px, `0x56983ba6d346f089`.
`fixtures/embedded/tests/partial.rs` keeps the panel's memory as a host
array written only by what was sent, and after every step it is the
frame painted whole: 0 px differ. The label change moved 93 px of it
(the setup, asserted). With the damaged regions not sent, "after the
label change the panel is not the frame painted whole: 93 px differ".

**The kill, in the units measured** (`docs/plan-goal-fixes-d06e7bec.md`
T92.43, confirmed by the owner 2026-11-17), each printed by
`just stack` beside its bound. **It did not fire.**

| | measured | bound |
|---|---:|---:|
| pixels sent for one label change | **209** | 7,680 (10% of the panel) |
| RAM: the tree, `Streaming<18>` and the line buffer, on the target | **9,432 B** (3,360 + 952 + 5,120) | 24,576 B (the RAM row) |
| stack: one update, the label change | **2,168 B** | 4,096 B (the stack row) |
| stack: one update, the caret shown (the whole panel) | **2,280 B** | 4,096 B |

Measured at T92.43. Since R-g-close-49's field the tree is 8 B larger
and so is the stack: 9,440 B of RAM, and 2,176 B and 2,288 B for the two
updates (`just stack`, 2026-11-20); the five lines above are unchanged.
`Streaming`'s 18 slots are the busiest frame's (the focused field's), and
the test holds them equal: a frame longer than its slots answers
`Damage::All`. On the host the RAM line reads 9,536 B, whose pointers
are twice the target's; the gate reads the target's. The update's stack
is the layout, the observed walk and a band's walk, against 1,264 B for
the hand-assembled cold frame and 1,256 B for one band's walk alone.

**The caret was the whole panel.** Showing it adds one command (a rect),
and `Streaming` keeps one buffer and answered a length change with
`Damage::All` (its rustdoc says why it does not align two streams: that
would double its slots). So 19 px of caret cost 76,800 px sent, 367
times the label change. The plan recorded this and filed it rather than
fixing it here: R-g-close-48 (`docs/results-review-d06e7bec.md` §7). A
blink drawn as a colour change, with the rect always present, would keep
the count and send the caret's own box; the framework has no blink to
draw so.

**Since M92/T92.66 it is a tenth of it.** `Streaming` compares a frame
of another length position by position, with its one buffer: a position
the previous frame did not reach is new, and the positions a shorter
frame left are damaged with the ink their slots still hold. The caret
then costs itself and every command after it, **7,653 px in 3 regions
and 27 bands** under qemu (`just stack`, which now holds it to the same
10% bound as the label: 7,680), and the panel is still the frame painted
whole (0 px, `partial.rs`). Fold of every row sent `0x10caab90d17f6a2e`.
The update's stack is 2,200 B for the label and 2,312 B for the caret
(bound 4,096); `firmware_partial` grew 356 B of `.text` on `size`
(`just firmware-delta ce4319c1`), the other five +0. **Re-read
2026-12-02 at M95/T95.16** (`just stack`): 9,728 B of RAM (tree 3,656 +
952 + 5,120), and 2,264 B and 2,384 B for the two updates -- M63 moved
them to 2,240 / 2,360 B (its sections below) and M95/T95.28's clip
context +24 B each. Since T95.16 they are judged against a model of their
own, `partial_stack_bytes` ("The partial path's model", below). **Re-read
2026-12-04 at M96/T96.18 (R-j-embedded-4): 10,032 B of RAM** (tree
3,656 + session 304 + 952 + 5,120). Every RAM figure in this section
before it left out the session's `InputState` and `Boundaries<16>`,
which `Partial` holds beside the tree and every update reads; a `const`
assertion in `fixtures/embedded` now holds `partial_ram()` to every byte
of `Partial`. Printing the session's bytes in the RAM line cost
`firmware_partial` +108 B of `.text` (`just firmware-delta 6944842c`; the
other six +0). After a frame longer
than its slots a length change still answers `Damage::All`, because
nothing past the array was kept. Pinned in
`crates/fulgurite/tests/retain_align.rs` (`streaming_*`).

**The clip context — M95/T95.28 (R-h-close-35), 2026-12-02.** Every
recorded command is now signed with the clips it is drawn under, so a
clip that appears at another slot damages the unchanged command it now
clips. `firmware_partial` grew **+380 B** of `.text` on `size` (38,170 →
38,550, `just firmware-delta 6bd12c3c`; the other six +0), and the
update's stack +24 B each, 2,240 / 2,360 → **2,264 / 2,384 B** (bound
4,096): `Recording` carries a `ClipContext`, one `u64` per clip depth the
rasterisers keep. Shipped on the owner's word over its kill rule; the
instruction counts are `docs/plan-review-fixes-282f4ac4.md` §6, T94.24.

**Flash.** `firmware_partial` was **36,978 B** of `.text` on `size` at
T92.43, under the 47,104 B ceiling with 10,126 B left, and 63,744 B on
`release` (the binaries table above has the current figure; T92.96 has
added 764 B since, none of it the partial update's).
`check_text.sh` prints the rasteriser's share by crate on both builds,
as a record:

| | `size` (LTO; a floor) | `release` (names build) |
|---|---:|---:|
| `fulgurite_device` (the canvas) | 4,272 | 12,366 |
| `fulgurite::raster` (the kernels it shares with the desktop) | 708 | 0 (inlined) |
| **the rasteriser** | **4,980** | **12,366** |
| `fulgurite::retain` (`Recording`, `Streaming`, `Damage`) | 5,008 | 10,128 |
| `fulgurite::display::Scaled` | 1,368 | 2,496 |

**Retention's share is mostly commands this tree never paints.**
`Recording` is reached through a `&mut dyn Painter`, so its vtable holds
a hashing body for every `Painter` method: on `size`, the glass, path,
gradient, line, shadow and image bodies are 2,260 B of the 5,008, and
the tree paints none of them. A leaf firmware cannot prune them without
statically dispatched paint, which `Node::paint` does not have.

**R-g-close-24 is decided against here.** It asked whether a retention
that observes nothing should let the recording wrapper be skipped,
saving `Recording`'s 1,446 B on the driver twin. The one firmware that
paints through the wrapper retains, and needs every observation; the
other five call `pass::paint` and link no `Recording` at all; and the
wrapper is unconditional only on the driver, which no firmware runs
("The frame driver, on a firmware", above). A skip would shrink a record
binary and nothing gated, so it stays the lever R-g-close-25 records if
T92.30's decision is reopened.

### What a small tree pays for — M92/T92.44 (2026-11-20)

**A text field's desktop editing is a feature now** (R-g-emb-7).
`fulgurite-widgets`' `editing` holds `TextInput`'s word movement, Shift
selection, Home and End, select-all, double- and triple-click selection,
and the clipboard's paste and copy. `alloc` implies it, so every `std`
build has it as before; the leaf tier, which takes neither, keeps
typing, Backspace, Delete, Left and Right by `char`, Enter, Escape, and a
press and a drag. A key the leaf field no longer handles is not consumed
(`fixtures/embedded/tests/leaf_editing.rs`, red by "Ctrl+A was consumed
on the leaf tier" with the feature asked for), and with the feature on
Ctrl+A and copy still give the field's text
(`crates/fulgurite-shell/tests/clipboard.rs`, red by `None` against
`Some("needle")` with the select-all arm compiled out).

**What it was**, by `nm -S` on `firmware_interactive`'s names build
(`release`) before the change: `edit::word_at` 798 B, `next_word` 704,
`prev_word` 694 and `printable` 628, the field's `paste` 370 and
`selection` 134, its two word moves 184, and the two Unicode lookups the
word test reaches (`alphabetic` and `n`, 300 B each): **4,112 B** of
`.text`, before their tables in `.rodata`. The double click's word and
the paste filter were reachable in a firmware with no keyboard at all.

**What it saves**, `just firmware-delta f84a3cd4 print`, on `size`:

| binary | `.text` | `.rodata` |
|---|---:|---:|
| `firmware_interactive` | **−2,358** (37,492 → 35,134) | **−2,188** (the Unicode tables) |
| the other five | +0 | +0 |

The other five never dispatch to the field, so none linked the editing.
`scripts/check_text.sh` holds `edit::word_at`, `next_word`, `prev_word`
and `printable` at 0 symbols in both firmwares with a field, in both
builds; the plant `text-editing-in-leaf` asks for the feature and goes
red by name ("firmware_interactive: 1 edit::word_at symbols linked,
bound 0"). `TextArea` kept its keys in every tier until M92/T92.45
(R-g-close-50), because gating it gated the word functions themselves, in
`crate::edit`, which T92.96 was editing at the time. Its desktop keys are
the same feature's now, and so are `word_at`, `line_at` and the two
modifiers, which no leaf caller asks; the leaf text area keeps typing,
Enter, Backspace, Delete, Left and Right, Up and Down
(`tests/leaf_editing.rs`). No gated firmware holds one, so the six move
+0 B; a record firmware of one leaf `TextArea`, built for the
measurement and not kept, fell from 5 of the word symbols to 0 on the
names build, and 3,094 B of `.text` and 2,188 B of `.rodata` on `size`
(23,704 to 20,610 and 13,700 to 11,512).

**Three widgets reach the leaf tier** (R-g-widgets-5). `Tree`,
`Pagination` and `RangeSlider` allocate in none of layout, paint or
events, and were behind the widgets crate's `alloc` only because
`DataGrid`, `NumberInput` and `SearchField` shared their modules. The
first two stay in `data.rs`, now in every tier, with `DataGrid` moved to
`grid.rs` behind `alloc`; `RangeSlider` is `range.rs`. A leaf tree naming
the three (`fixtures/embedded`'s `DataUi`) did not compile before
("could not find `Tree` in `fulgurite_widgets`", and the same for the
other two); it lays out and paints now (`tests/data_widgets.rs`: 20
commands, 26 glyphs, each with a box), and `firmware_data`, a record
binary `just thumb` links, was **10,228 B** of `.text` on `size` at
`ae73aa30`. **It is not a gated figure, and this doc does not keep it
current:** its size today is what `just firmware-delta` prints beside the
six gated binaries (since M94, R-h-close-27; until then a change to what
only it links read +0), unbounded unless a bound names it. It read
10,744 B at `b733260f`, 516 B over the figure above, which said "is"
without a date until M94/T94.23 (R-h-close-33). The
six gated firmwares move +0 B (`just firmware-delta 0fd5714c`). Their
accessible bodies were already the core's `a11y`'s, as every widget's
is (`a11y_items!`). The pickers stay behind `alloc`: they format into a
`String` in paint, and T92.72 rewrites that first.

**`InlineText` still validates on every read, and is decided against**
(R-g-emb-12). The finding is true: `as_str` runs `core::str::from_utf8`
over the buffer each time. Counted with a probe in `as_str` (not kept)
on `Partial`'s device tree with a 41-byte field: **3 calls per band
walk**, all of them the field's (41 bytes each), so 90 calls and
3,690 bytes validated for a whole 30-band frame, 14 calls and 554 bytes
for the label change's three bands, and 3 calls for a frame in which
nothing changed. The validation is `core::str::converts::from_utf8`,
368 B of `.text` on `size` in the two firmwares with a field. The fix
the plan names cannot be built: with no `unsafe`, which the plan
excludes, the only way from bytes to a `&str` is `from_utf8`, so an
invariant kept "at mutation" still has to be proved again to be read,
and a cached flag cannot stand in for the proof. What would remove it is
the finding's own fallback, one audited `from_utf8_unchecked` in a
crate of its own, which is an owner's decision this task does not take;
reading the field once a walk instead of three times is the cheaper
lever, and is `TextInput`'s, not the buffer's. Against the bus it is small: the same
whole frame sends 76,800 px, 31 ms at 40 MHz (T13.0's figure).

### When the heap runs out — M92/T92.45 (2026-11-20)

**The `alloc` tier aborts on heap exhaustion; it does not degrade**
(R-g-robust-4). Nothing in the framework calls `try_reserve` or names an
allocation-error handler: a repeater's window of row instances, an
arena's states for it and a `String` row's text are all infallible
growth, so a frame that asks for more than the heap holds ends the
program in that frame. Under `std` that is the standard library's
"memory allocation of N bytes failed" and SIGABRT; on a `no_std`
firmware with `alloc` it is the firmware's own panic handler, which
Rust's default allocation-error handler calls. The leaf tier allocates
nothing and cannot reach this.

`fixtures/embedded/tests/heap_exhaustion.rs` (`just thumb`, on the
`no_std` core with `alloc`) records it, under a global allocator capped
at 64 KB live, each case in a child process:

| one frame of a `Repeat<Label<String>>` in the 240 px panel | rows | heap at the frame's peak | under a 64 KB cap |
|---|---:|---:|---|
| 1,000 rows of 16 px | 16 | 3,408 B | completes |
| 100,000 rows of 0.05 px (`Repeat::MAX_WINDOW` rows) | 4,096 | 786,768 B | **SIGABRT**: "memory allocation of 360448 bytes failed" |

The refused request is the arena's states for the window: 4,096 rows of
one 88 B `NodeState` each. `MAX_WINDOW` is a constant, so a consumer
cannot lower the window's ceiling to fit a heap. Whether frame-path
growth should degrade instead (fewer rows, a dropped frame with whole
damage, a count the host reads) is filed as R-g-close-53
(`docs/results-review-d06e7bec.md` §7), not designed here.

*(Re-read 2026-11-22, at `cfccd985`, before T93.3 changed anything: the
uncapped frame peaks at 754,000 B, and the request refused is 327,680 B,
the window's 4,096 row instances at 80 B each, which are now allocated
before the arena's states. The 16-row frame peaks at 3,280 B. The
figures above are T92.45's, kept as measured.)*

**Decided by M93/T93.3 (R-g-close-53): the abort stays the policy, and
the window's cap is the consumer's.** Two shapes were prototyped and
linked for `thumbv7em-none-eabihf` on the `size` profile, in a scratch
probe binary (one frame of a `Repeat<Label<String>>` at the `alloc` tier,
the fixture's refusing allocator, not committed): no gated firmware links
a repeater, so `just firmware-delta` reads +0 B on all six for either
shape, and K4 cannot tell them apart.

| the probe's `.text` on `size` | not used by the tree | used |
|---|---:|---:|
| before T93.3 | 14,036 B | |
| **(b) consumer cap + stated bound, as shipped** | 14,270 B (+234) | 14,294 B (+258) |
| (b) without the exact reservations | 14,040 B (+4) | 14,060 B (+24) |
| (a) fallible growth: `try_reserve_exact` on the window, the arena and the slot table, halving until all three fit, and a truncation count | 14,540 B (+504) | 14,544 B (+508) |

(a) costs about twice what (b) does, and it is not the whole of a
fallible frame either: a row's own allocations (a `Label<String>`'s text
through its bind) and every other growth stay infallible, so a window
that reserved just under the heap still ends the program in the bind.
So (b) ships. The exact reservations are most of its cost, and they are
what makes the bound a bound: `Vec`'s doubling would hold up to twice
the rows, and a one-node row's style row rounded up to four `Style`s.

What ships: `Repeat::with_window_cap` (clamped to `MAX_WINDOW`, which
stays the ceiling for reload input), `Repeat::HEAP_PER_ROW` (the row's
instance, its arena states, its slot index) and `Repeat::heap_bound`
(`window_cap * HEAP_PER_ROW` plus the style row). The window, the arena's
states, the slot table and the style row each reserve exactly, so a
full window meets the bound to the byte. Outside it: a row's own fields,
and, while a window grows, the old buffer beside the new for the copy
(below twice the bound).

`fixtures/embedded/tests/heap_exhaustion.rs` holds it, under the same
64 KB cap, at `HEAP_PER_ROW` = 176 B on the host:

| one frame in the 240 px panel | rows | heap at the peak | bound (`heap_bound` + the rows' text) | under a 64 KB cap |
|---|---:|---:|---:|---|
| 100,000 rows of 0.05 px, uncapped | 4,096 | 754,000 B (disarmed) | | **SIGABRT**: "memory allocation of 327680 bytes failed" |
| the same, capped at (64 KB / 2) / (176 + 16) B = 170 rows | 170 | 31,364 B | 31,364 B | completes |
| grown from 115 rows to the 170-row cap | 170 | 31,364 B held | 31,364 B | |
| 1,000 rows of 16 px, uncapped | 16 | 3,028 B | | completes |

Each injection fires by name: the cap ignored (the code before T93.3)
aborts the capped child; any one of the window's, the arena's or the
slot table's exact reservation undone leaves the grown window holding
36,164, 36,644 or 31,844 B against 31,364; the style row's undone puts the
capped peak at 31,616 B.

### A timer, below std — M92/T92.31 (2026-11-18)

`Timers`, `Outbox` and `Subs` were fixed arrays in a module gated on
`std`, so a firmware could not name `Timers::every` (E0433: "could not
find `spawn` in `fulgurite`"; R-g-critic-2 of
`docs/results-review-d06e7bec.md`). They are in `fulgurite::deferred`
now, in every tier, with the two steps of a frame that drive them
(`deferred::fire`, `deferred::drain`) and the `App::now` hook that turns
a firing into a message with no thread and no channel
(`docs/seams-decision.md` §3).

**What it costs a firmware that asks for none: nothing.**
`just firmware-delta c2db6a91`, `.text` on `size`: `firmware` +0,
`firmware_interactive` −4, `firmware_bind` +0, `firmware_cascade` +4
(`.rodata` +4, +0, +0, +0). K4 is 550 B, and T92.31's kill rule was an
unused table costing an existing firmware more than that. The provided
`App::timers` answers `None` statically and the whole path folds away.
`scripts/check_text.sh` holds it as a count, not as bytes: 0
deferred-work symbols in each of the four, in both builds.

**What it costs a firmware that has one: 1,384 B** at T92.31, with the
tables at 8 and 32 (1,080 B at T92.36, above). `firmware_timer` is
`Device`'s tree with one 120 ms timer, an outbox and `App::now`, run for
3,000 simulated ms: 21,060 B, against `firmware_bind`'s 19,676 B for
the same tree, one bound label and two frames. By a symbol diff of the
two, 1,084 B of it is the session loop in `_start` (fire, drain, bind
and frame, with the table code inlined), 142 B the millisecond
conversion and 88 B two 64-bit shift routines; `u32`'s formatting is 32
B larger for being reached directly. `.rodata` is 12,460 B.

**Three things the first build linked and this one does not**, each
found by a symbol diff against the bind-only firmware and each a
library routine nothing else in the firmware calls. The first build was
23,496 B:

| routine | bytes | what called it | now |
|---|---:|---|---|
| `compiler_builtins::mem::memmove` | 1,560 | the outbox shifting its queue down after a drain (`copy_within`; an element loop is recognised as the same call) | the outbox is a ring, and a drain pops |
| `u64_div_rem` with `__udivmoddi4` and `__aeabi_uldivmod` | 932 | how many periods a long frame covered | 32-bit division, one instruction, when both operands fit (a period and an overshoot up to 71 minutes); 64 rounds of shift and subtract past that |
| `__aeabi_ul2f` | 106 | the deadline, `u64` µs to `f32` ms | converted from two 32-bit halves |

**No `f64`.** The conversion was `(ms as f64 * 1000.0).round() as u64`,
which does not build below `std` (no `round`) and would have linked
soft double-precision arithmetic, which this document's thresholds hold
at zero. It is integer now and equal to the old formula bit for bit:
`deferred::tests::to_us_is_the_f64_formula` compares the two over more
than 20,000 bit patterns.

**It runs.** `fwq` runs the same session under qemu and
`scripts/check_stack.sh` (`just stack`) holds its count: "handler ran 25
times over 3000 ms (bound 25)", the figure `fixtures/embedded/tests/timer.rs`
asserts on the host against the `no_std` core. The session's calls used
**1,304 B** of stack on `size` at T92.31, 80 B over the cold frame it
contains (1,408 B since T92.36).
With the timers never advanced the line reads 0 and the recipe fails by
name.

**The gate reads types, not a module.** The count of deferred-work
symbols was a pattern on `fulgurite::(inbox|spawn)::`. Moving the tables
out of `spawn` would have left it printing "0 task symbols (bound 0)"
for a firmware that links a timer: with the old pattern restored, the
bind-only firmware with a planted timer (+1,372 B) prints exactly that.
The pattern names `Timers`, `Outbox` and `Subs` now, bound 0 on the
four, and a floor of 1 on `firmware_timer`'s names build, because that
binary exists to price them. Both directions are planted
(`scripts/selftest/plants/build/text-timer-in-bind.sh`,
`text-timer-none.sh`).

### The size profile is the gated one — D15 (2026-11-18)

Through M92's group 0 every gate here judged Cargo's default release
profile (opt-level 3, no LTO, 16 codegen units), which no device ships
(R-g-mem-5, R-g-emb-9, R-g-deps-2 of `docs/results-review-d06e7bec.md`).
D15 (`docs/plan-goal-fixes-d06e7bec.md` §4) moves them to the `size`
profile T92.2 measured ("The profile a consumer ships" below). **This
section is where the current budget is defined**; the 80 KB ceiling and
the 1,000 B K4 of `docs/plan-iced-roadmap.md` (D5, K4) are the history
it was scaled from.

- **The ceiling: 46 KB (47,104 B)**, on `firmware_interactive` and the
  other three alike. The 80 KB ceiling was 81,920 B over a
  `firmware_interactive` of 64,504 B, a ratio of 1.2700. The same
  headroom over the `size` figure is 36,992 × 81,920 / 64,504 =
  46,980 B, which is 45.88 KB, rounded up to a whole kilobyte. It leaves
  10,112 B over `firmware_interactive` (78.5% of budget, where the old
  one stood at 78.7% of 80 KB), and is 9.0% of the part's flash.
- **K4: 550 B a task on `firmware_interactive`**, by
  `just firmware-delta <parent>`. 1,000 B scaled by the size ratio,
  36,992 / 64,504 = 0.5735, is 573 B, rounded to the nearest 50 B.
  `scripts/firmware_delta.sh` builds both sides under `size` and prints
  the profile; a base commit older than the profile is built under this
  tree's definition of it.
- **The stack: unchanged**, 4 KB and the model `stack_bytes`. Every
  `size` figure is under its `release` one ("The stack, under each").
- **The headline row** is the `size` paint-only `.text`, held to 1%.
- **The opt-level 3 column is kept and gates nothing.**
  `scripts/check_text.sh` prints it per binary on every run
  (`record (release, not gated)`), and `just profile-sizes` prints all
  three profiles.

**What each gate reads, and from which build.** The `size` profile is
fat LTO, and LTO inlines by its own judgement: the interactive firmware
holds 0 `cascade_range` symbols and the bind-only one 0 B of
`fulgurite::bind::` code under it, with the code present. A name read
from the gated binary would report "this binary prices nothing" for
three of the four. So `scripts/lib/firmware.sh` builds the same sources
twice, and each quantity is read where it exists:

| what | read from | measured at the switch | bound |
|---|---|---:|---:|
| `.text`, each binary | `size` | the table above | 47,104 B |
| paint-only `.text` against this headline | `size` | 17,092 B | ±1% |
| cascade-only minus paint-only `.text` | `size` | 1,966 B | 2,304 B (was 3,072 B over 2,192 B on `release`) |
| the binding's own symbols, summed | `release` (names) | 778 B | 896 B (was 1,024 B) |
| "the code this binary prices is linked" (`pass::dispatch`, `on_event`, `cascade_range`, `update_marked`, `Toggle`) | `release` (names) | 2 / 10 / 1 / 2 / 39 in `firmware_interactive` | ≥ 1 each |
| soft `f64`, deferred-work symbols, `on_event` and `Node>::hit` where forbidden | both | 0 | 0 |
| float formatting | both; it can only show on `release` | 0 | 0 |
| `.bss`/`.data` statics (`scripts/check_bss.sh`) | `size` | 1 or 2 exempted symbols | 0 unexempted |
| the stack (`just stack`) | `size` | 1,232 B a cold frame | 4,096 B and the model |
| K1, a `.lss` sheet's bytes (`scripts/check_lss_parity.sh`) | `size`; its `cascade_range` precondition on `release` | identical | identical |

Three things the injections at the switch showed, each of which decided
a row above:

- **Float formatting is invisible on `size`, and not because it is
  cheap.** `scripts/selftest/plants/build/text-float-fmt.sh`'s
  `f32::clamp` links 18 float-formatting symbols and +22,842 B of
  `.text` into the `release` paint-only firmware. Under `size` the same
  edit links 0 symbols and moves `.text` by −14 B: the fixture's panic
  handler ignores its argument, so with `panic = "abort"` and the whole
  program in view the linker drops every panic message. A device whose
  handler prints the message pays the 22.8 KB, so the class stays
  forbidden and is read on the build that can show it.
- **Soft `f64` and a vtable's functions survive LTO.** The soft-`f64`
  plant reads 6 symbols in both builds (+2,306 B on `size`). The
  alloc-tier record, where the arena loop's vtable is linked, reads 4
  `on_event` symbols on `size` and 10 on `release`, and a cascade delta
  of 13,460 B against the gated tier's 1,966 B.
- **A static survives too**, so `scripts/check_bss.sh` needed no second
  build: both of its plants name their static under `size`.

The alloc-tier record at the bottom of `scripts/check_text.sh` is built
under the gated profile now (it was hard-coded `--release`): paint-only
21,734 B, cascade-only 35,194 B.

**Everything from here to "The profile a consumer ships" is dated
history on the `release` profile**, with the 64 KB and then the 80 KB
ceiling it was judged against.

The 2026-09-26 headline read 27,732 B `.text` and 12,860 B `.rodata`; the
build had moved +236 B (+0.85%) by 2026-09-27, inside the gate's 1%, so
nothing asked for it to be rewritten. M52/T52.0's rule is that the budgets are
re-measured before any of its tasks moves them, whatever the tolerance.

### The binaries a device actually is — M52/T52.0

**The paint-only firmware above never dispatches, binds or cascades**
(R11-F4, `docs/plan-embedded-footprint.md` §1.1), so the gates reading it
could not see M29 and M33 grow binding and dispatch. Three more binaries
link what a device does, over the same tree (`fixtures/embedded/src/lib.rs`
writes it once, for `Panel` and for `Device`, whose tree adds one bound
label). Same target, same release profile, measured 2026-09-27 at the
commit that adds them, before any M52 task changed the core:

| binary | what it runs | `.text` | of 64 KB | `.rodata` | `.data` | total (`size -A`) |
|---|---|---:|---:|---:|---:|---:|
| `firmware` | one frame | 27,968 | 42.7% | 12,864 | 0 | 41,049 |
| `firmware_interactive` | cascade, press + release, a typed character, one `#[bind]`, `Boundaries<16>` | **52,814** | **80.6%** | 19,410 | **4** | 72,445 |
| `firmware_bind` | one `#[bind]` update, no dispatch | 46,610 | 71.1% | 18,042 | **4** | 64,873 |
| `firmware_cascade` | `cascade_deep_with`, no dispatch | 43,886 | 67.0% | 17,926 | 0 | 62,029 |

**Re-measured after rebasing M52 onto M48 and M51** (2026-09-27, before
T52.4): the paint-only figures above did not move; the other three each
grew by ~3.7 KB of `.text` and ~2.2 KB of `.rodata`:

| binary | `.text` | of 64 KB | `.rodata` | total (`size -A`) |
|---|---:|---:|---:|---:|
| `firmware_interactive` | **56,486** | **86.2%** | 21,598 | 78,305 |
| `firmware_bind` | 50,282 | 76.7% | 20,230 | 70,733 |
| `firmware_cascade` | 47,618 | 72.7% | 20,114 | 67,949 |

Every new named symbol is `TextInput`'s word movement
(`move_word_left`/`move_word_right`, `edit::next_word`/`prev_word`/`word_at`)
and the Unicode `alphabetic` and `n` tables its word test reads. The
paint-only firmware links none of it, because nothing there reaches
`TextInput::on_event`. The interactive build pays it as the real price of
a keystroke; **the bind-only and cascade-only builds pay it through the
vtable alone** — R12-F4 and F-NEW-2 made visible a second time, by code
neither binary can call.

**At the end of M52** (2026-09-27, T52.3–T52.5 and T52.7 landed, on
M48 and M51) — the figures the gates held then; M55/T55.5 has since moved
the cascade and interactive rows (its section below):

| binary | `.text` | of 64 KB | `.rodata` | `.data` | total (`size -A`) | forbidden symbols |
|---|---:|---:|---:|---:|---:|---|
| `firmware` | **27,964** | 42.7% | 12,864 | 0 | 41,045 | none |
| `firmware_interactive` | 55,922 | 85.3% | 21,194 | 0 | 77,337 | (dispatch is its price) |
| `firmware_bind` | 31,512 | 48.1% | 13,428 | 0 | 45,161 | 0 `hit`, 0 `on_event` |
| `firmware_cascade` | 29,304 | 44.7% | 13,828 | 0 | 43,349 | 0 `hit`, 0 `on_event` |

The paint-only `.text` moved −4 B over the milestone (alignment; no
symbol it links changed). The `alloc`-tier cascade record now prints 10
`on_event` symbols where T52.4's commit printed 17: identical-code folding
merges more of the default methods once the bind walk stopped
instantiating them, and the record is not a gate.

What each links that it should not, counted with `nm -C` (at the commit
that added them; the counts did not change with the rebase):

| binary | `__ln_site` in `.data` (F-NEW-1) | `Node>::hit` (F-NEW-2) | `on_event` (R12-F4) | float formatting / soft `f64` |
|---|---:|---:|---:|---:|
| `firmware` | 0 | 0 | 0 | 0 / 0 |
| `firmware_interactive` | 1 (4 B) | 10 | 17 | 0 / 0 |
| `firmware_bind` | 1 (4 B) | **10** — it hit-tests nothing | 17 | 0 / 0 |
| `firmware_cascade` | 0 | 10 | **17** — it dispatches nothing | 0 / 0 |

The interactive build is **80.6%** of the ceiling, not the 88.6% the
re-triage measured: its probe was not committed, and these binaries are
rebuilt from the plan's description, so the two are different programs.
The *shape* reproduces exactly — each finding shows in the binary that
should exhibit it, and in no other.

**The release window** (F-NEW-3): `examples/minimal`, `cargo build
--release`, the window crate's default features, no `reload`, no agent.
`.text` 2,743,702 B, of which **14 `fulgurite_shell::recover::`
symbols, 13,964 B**, where rule 3 of `docs/plan-panic-recovery.md` says
there should be none — the re-triage's count and byte total, to the
byte. With `--features fulgurite-winit/reload` the count is the same
14, which is the finding: the `cfg` decides behaviour and not the link.
`just release-window-shape` holds both, marked expected red until T52.7.

**Closed by T52.7** (on the tree rebased onto M48 and M51): the policy is
a type, `session::RecoverPolicy`, and a release window without `reload`
links **0** symbols defined in `recover::` — **.text 2,714,086 B**,
against 2,740,854 B with the recovering marker forced into the same
build: **26,768 B** of `.text`, twice the recover module's own 13.3 KB,
because the guarded arms' `catch_unwind` paths go with it. With `reload`
the count is 8 symbols, 13,328 B, as it must be. What remains is the drop
glue of `Host`'s always-`None` failure field (3 × 118 B), which is data
every host carries under `panic = "unwind"`; the gate counts symbols
*defined* in the module and prints the glue beside the count.

**The gates read all four since T52.1** (R11-F4). `scripts/check_text.sh`
prints each binary's `.text` against the same ceiling (64 KB until
2026-09-30, 80 KB since, D5) — the interactive build keeps it, because an application that handles input
is the ordinary case and not a larger product
(`docs/plan-embedded-footprint.md` §2.5); needing more is a re-budget
argued here. Before reading a number, each binary asserts the code it
exists to price is linked: the interactive one counts `pass::dispatch`,
`on_event`, `cascade_range` and `BindSite`, and a build with its
dispatch calls deleted fails with `0 pass::dispatch symbols linked`.
`scripts/check_bss.sh` runs the zero-framework-statics check on each and
names a static by its **full** demangled name; it used to cut the name at
its first space (`<embedded::Device`), so no exemption could have matched
the binding cache. The three findings in the second table above are
committed as expected red, each naming the task that turns it green.

### A binding's cache claims no flash — M52/T52.3

The `4` in the `.data` column above was F-NEW-1: the derive's per-binding
`BindSite` static began at `usize::MAX`, so it was initialised data —
stored in flash, copied to RAM before `main`. `BindSite` now stores the
index plus two, with `0` for "not looked up" and `1` for "nowhere", so a
new site is all-zero and lands in `.bss`: **`.data` is 0 B in all four
binaries**, and the interactive and bind-only builds each carry one 4 B
binding cache in `.bss`. It is still a framework static, the only one
this profile has, so `scripts/bss.allow` exempts it **by pattern**
(`glob: *::update_marked::__ln_site`) with the argument — bounded by the
source text, one per `#[bind]`, 4 B of zeroed RAM each — and
`scripts/check_bss.sh` prints `1 binding cache(s) (4 B, exempt by
pattern)` per binary so the exemption is visible. Putting "unknown" back
at `usize::MAX` fails the `.data` assertion at 4 B on both binaries;
removing the pattern lists the static by its full name.

### A stylesheet costs the cascade, not a vtable — M52/T52.4

`cascade_deep_with`, `cascade_arenas_deep` and the scoped cascade's
per-root loop each called `tree.node_mut(i)` for every node and handed the
`&mut dyn Node` to `cascade_arenas`, whose body was compiled out without
`alloc` — so the loop did nothing and the coercion linked the whole
`Node` vtable (R12-F4). The three loops, and `cascade_arenas` itself, are
gated on `alloc` now. `scripts/check_text.sh` gates the leaf tier and
records the `alloc` tier:

| cascade-only firmware | `.text` | paint-only | delta (bound 3,072) | `on_event` / `Node>::hit` |
|---|---:|---:|---:|---:|
| leaf, before (after the M48/M51 rebase) | 47,618 | 27,968 | 19,650 | 17 / 10 |
| **leaf, after** | **29,308** | 27,968 | **1,340** | **0 / 0** |
| `alloc` tier (record, not gated) | 57,378 | 27,964 | 29,414 | 17 / — |

**The `alloc` tier still pays**, as §2.4 of
`docs/plan-embedded-footprint.md` says it would: there, arenas exist and
the loop must ask every node whether it owns one, through the vtable,
until a derive-computed "has arenas" constant lets it skip the types that
cannot (M26 Phase D finding 9, promoted and not built). Putting the loop
in `cascade_deep_with` back un-gated returns the leaf build to 47,618 B,
17 `on_event` and 10 `hit`, and the gate fires on all three.

### The cascade repairs lengths — M55/T55.5 (2026-09-27)

The cascade now asks each rule whether it carries a length that cannot
be laid out, and runs a cold repair pass when one does
(`docs/results-derive-dx.md` T55.5). The firmware links both for every
build that cascades; the paint-only headline does not move. Leaf tier,
`scripts/check_text.sh`:

| binary | `.text` before | after | delta |
|---|---:|---:|---:|
| `firmware` (headline) | 27,964 | 27,964 | 0 |
| `firmware_cascade` | 29,304 | **30,184** | +880 (delta over paint-only 1,340 → **2,220**, bound 3,072) |
| `firmware_interactive` | 55,922 | **56,802** | +880 (86.7% of 64 KB) |

**Three shapes were built to get there**, each measured on this table: a
repaired copy of every applied patch (+1,504 B on both), the same with
`apply_to` out of line (+960), and a pass against each kind's own
defaults (+964, the defaults are a `fn` call per node). The shipped pass
compares against `Style::default()`'s constants, and the per-sheet
question (`Patch::needs_repair`, 484 B) is written apart from the lint's
field-naming `Patch::repairs`, which firmware does not link.

### A binding links no vtable — M52/T52.5

`bind::node_of` coerced every table node to `&dyn Node` to read its
address, size and kind (F-NEW-2). It asks `Widget::bind_walk` now, which
the derive answers on concrete types. The bind-only firmware, before and
after (leaf tier, after the M48/M51 rebase and T52.4):

| bind-only firmware | `.text` | `Node>::hit` / `on_event` | binding's own symbols (bound 1,024) |
|---|---:|---:|---:|
| before | 50,282 | 10 / 17 | — |
| **after** | **31,512** | **0 / 0** | **778 B** |

**The plan's bound was the wrong quantity.** It asked for the bind-only
binary within 1,024 B of the paint-only one; it is 3,548 B over, and the
symbol diff says why: the bind-only binary holds a *different tree* —
`Device`'s, one more label, whose layout, place and paint are ~2.2 KB
larger than `Panel`'s — and runs a second frame. What a binding itself
links (`bind::format_into`, `BindSite::get`, `update_marked`,
`TextTarget::set_str`) is **778 B**, and that is what `check_text.sh`
bounds at 1,024, printing the whole-binary delta beside it as a record.
The `u32` formatting a `"{}"` binding needs (`core::fmt::write` and
friends, ~0.7 KB) is outside both: it is the format string's price, and
a device that formats anything pays it. Routing the derived walk back
through `&dyn Node` puts 13 `hit` and 17 `on_event` symbols back and the
binary at 50,338 B; the gate fires on all three counts.

### The stack, measured — M52/T52.6

*(The model's slope and intercept are M97/T97.16's since 2026-12-05,
"The stack, swept to depth 16" below.)*

**The stack row reported a model as a measurement** (R11-F3): it was
`stack_bytes(DEPTH)`, depth × 272 B, and the fixture asserted that model
at compile time. `fixtures/embedded/src/bin/fwq.rs` runs under qemu
(`-M mps2-an386`, a Cortex-M4F), paints the stack before each call and
scans for the deepest word the call overwrote; `just stack`
(`scripts/check_stack.sh`, in `check-extra`) holds the figures. Measured
2026-09-27 on the core T52.0 measured (T52.1 and T52.2 changed scripts
and the fixture only), `Device`'s tree, depth 3:

| call | release | dev (recorded, not gated) | model before | model now |
|---|---:|---:|---:|---:|
| calibration: a known 2,000 B local | **2,032** (bound 2,000–2,100) | 2,204 | | |
| cold frame | **1,192** | 6,996 | 816 | 1,328 |
| warm frame | 1,072 | 6,724 | 816 | 1,328 |
| a typed character (`pass::dispatch`) | 556 | 3,332 | | |
| a bound update (`update_marked`) | 552 | 984 | | |

The depth sweep — `Panel`'s `Ui` wrapped in one, two and three more
columns, a cold frame each, release:

| depth | 3 | 4 | 5 | 6 |
|---|---:|---:|---:|---:|
| measured | 1,184 | 1,384 | 1,600 | 1,816 |
| `depth × 272` (the old model) | 816 | 1,088 | 1,360 | 1,632 |
| `512 + depth × 272` (the model now) | 1,328 | 1,600 | 1,872 | 2,144 |

A least-squares line through the sweep is **211 B per level plus
546 B**: the slope is under the 272 B the model already used, and the
old model had **no intercept**, so it was below the measurement at every
depth — by 368 B at depth 3. `desc::STACK_BASE_BYTES` is 512: the largest
residual over the 272 B slope (376 B, the device's cold frame) rounded up
for toolchain headroom. `just stack` fails if any release frame stops
fitting under the model, so the constant cannot drift back into a claim.

**What the gate catches that the assert cannot.** The review's `937885b`,
a 4 KB local in `TextInput::layout`: the cold frame measures **5,096 B**
(1,000 over the budget; the review measured 5,016 on its probe), `just
stack` fails naming `cold frame` and `warm frame`, and the compile-time
assert stays green because `DEPTH` did not change. Skipping the paint
makes the calibration read 61,688 B and fail before any figure is read.

**M85/T85.1 outgrew the model, and the bytes were recovered rather
than budgeted** (2026-10-06). `just ci 73f174c` failed `just stack`; run
at each commit since `2fcb000`, the step is exactly `0307c4c` (T85.1,
the derive's scan 2 as one body run in two rounds), with M86/T86.1 adding
8 B a level on top. Release, cold frames, the model unchanged:

| tree | `2fcb000` / `a21135b` | `0307c4c` … `73f174c` | `e77b7b2` (T86.1) | the fix | model |
|---|---:|---:|---:|---:|---:|
| `Device` (depth 3) | 1,184 | **1,408** | 1,408 | **1,216** | 1,328 |
| sweep, depth 3 | 1,160 | **1,376** | 1,376 | **1,200** | 1,328 |
| sweep, depth 4 | 1,376 | **1,672** | 1,680 | **1,440** | 1,600 |
| sweep, depth 5 | 1,608 | **1,968** | 1,984 | **1,696** | 1,872 |
| sweep, depth 6 | 1,840 | **2,264** | 2,288 | **1,952** | 2,144 |

**The cause, from the prologues** (`sub sp` after the register saves): a
one-child derived column's `layout` frame went from 128 B to **200 B**
(`Ui`'s 232 → 336, `DeviceUi`'s 256 → 368). `ops::Round::limits` took
`&self` and a `Length` by reference and returned `Option<Constraints>`
through a slot, so every derived row's and column's frame carried a
28 B `Round`, an 8 B `Length` and a 20 B `Option` beside the
`Constraints` its child's `layout` is handed anyway. **The fix** keeps one
body per field and the round's choices out of line, but asks
`ops::round_takes` and then `ops::round_limits`, which take the round as
scalars (registers) and return a bare `Constraints` straight into the
argument slot: the column's frame is **152 B** (`Ui` 256, `DeviceUi`
272), 48 of the 72 back, and the sweep's slope is about 251 B a level,
under the model's 272. Of the shapes tried: the same helper writing
through `&mut Constraints` kept 32 B (+328 B `.text`), the kind check
inlined kept 40 (+180). The `.text` cost of what shipped is **+180 B**
on `firmware_interactive` (`ops::Round::limits` −300, `round_limits`
+220, `round_takes` +30, `DeviceUi`'s `layout` +196, `DeviceControls`'
+34; the four-binary table's "T85.1 stack fix" column). **A per-level
frame is the derive's, not a widget's**, so this is the shape the model's
slope exists to catch: an extra temporary in emitted code costs every
level of every tree.

**The budget is a release budget.** The dev profile's frame is almost six
times the release one, over 4 KB at every depth; a dev firmware for this
part needs `opt-level = 1` for the `embedded` package
(`docs/plan-embedded-footprint.md` §2.6). The qemu figures are a model of
a Cortex-M4F, not a board: the exception frame and lazy FPU stacking a
real interrupt adds are not in them, and a board run is owed, not
claimed.

`Boundaries<256>` does not reach this profile: it is only `Host`'s
default, and `Host` is `std`.

**`#[bind]` is exercised without `std`** (M43/T43.8):
`fixtures/embedded/tests/bind_nostd.rs`, run by `just thumb` with the
fixture built alone, stores exactly 256 bytes of a 1,000-byte bound value
and cuts at a `char` boundary (255 bytes when the 256th is inside an
`é`). It is a test, not part of the fixture's library, so the firmware
above does not change. Until then no gate ran core's `no_std` bind branch
at all (R12-F2).

### The partial path's model — M95/T95.16 (2026-12-02)

*(Its slope and intercept are superseded by M97/T97.16, "The stack, swept
to depth 16" below: 1,512 B + 304 B a level.)*

`stack_bytes(DEPTH)` (512 + 272 per level) was fitted to a cold frame
painted into a `Checksum`, and `fulgurite::assert_stack_budget!` holds
that model to a budget. The path a panel without a framebuffer runs is
not that frame: `Partial::update` lays out what changed, walks the tree
into a `Recording` over `Streaming` to learn the damage, and walks it
again per band. On the fixture's device tree (depth 3) under qemu, on
`size`:

| call | stack | the cold model, 1,328 B | the partial model, 2,424 B |
|---|---:|---:|---:|
| cold frame | 1,328 B | 0 B to spare | — |
| partial update, the label change | 2,264 B | 1.70x | 160 B to spare |
| partial update, the caret shown | 2,384 B | 1.80x | 40 B to spare |

`just stack` judged `*frame` lines against the cold model and the two
partial lines against the 4 KB budget alone (R-i-embedded-2), so a
firmware writing `assert_stack_budget!(DeviceUi, 2048)` compiled and its
first caret update used 2,384 B. **The owner's Q2**: the macro promises a
cold frame and its rustdoc, the README and the book now say so; the
partial path has a **second model**, not the first scaled:
`partial_stack_bytes(depth) = stack_bytes(depth) +
1,096 B` (the intercept was PARTIAL_STACK_EXTRA_BYTES until T95.19's
refit, below), fitted from the caret's 2,384 B with
40 B of headroom, the sweep's margin. It is fitted at one depth: the slope
is assumed to be the cold frame's, since both walks descend the same tree.
fwq prints it beside both partial lines (`partial model 2424`), and
`just stack` fails a partial line above it, or one printed beside the
cold model instead. Injection (`build/stack-partial-over-model`): a 512 B
local in `Partial::update` reads 2,784 and 2,904 B, which the budget
passed and the partial model names.

**The slope, measured** (M95/T95.19, the owner's Q10, 2026-12-03). The
fit above assumed the cold frame's 272 B a level. `fwq_deep` runs the
same update (`embedded::update_tree`, `Partial::update`'s body generic
over the tree) on the device tree and on it nested one, two and three
levels deeper, on `size` under qemu:

| depth | label change | caret shown | T95.16's model | refitted model |
|---:|---:|---:|---:|---:|
| 3 | 2,016 B | 2,168 B | 2,424 B | 2,424 B |
| 4 | 2,088 B | 2,232 B | 2,696 B | 2,528 B |
| 5 | 2,392 B | 2,368 B | 2,968 B | 2,632 B |
| 6 | 2,432 B | 2,408 B | 3,240 B | 2,736 B |

About 95 B a level by least squares over each depth's larger update (a
first run, with the sweep inside `fwq`, read 103), with single steps of
16 to 304 B: **a third of the assumed slope**, so the model did not
under-estimate and no finding is filed; it over-estimated by 808 B at
depth 6. Refitted to a slope of its own: `partial_stack_bytes(depth) =
PARTIAL_STACK_BASE_BYTES + depth × PARTIAL_STACK_BYTES_PER_LEVEL`, 2,112 B
+ 104 B a level (the least-squares slope rounded up to a word multiple),
the intercept keeping depth 3 at the 2,424 B T95.16 judged, since the
device's own `Partial::update` reads 2,384 B there. The old form,
`stack_bytes(depth)` plus a 1,096 B intercept, is gone. The least headroom is the device's caret's, 40 B, as before;
the sweep's is 256, 296, 240 and 304 B at depths 3 to 6. `just stack` holds all eight sweep lines to the
model and the budget, refuses a sweep line of 0 B or fewer than eight,
and runs `fwq_deep`'s calibration as it does `fwq`'s. Plants:
`build/stack-partial-sweep-over-model` (512 B in `update_tree`, depth 3
label change 2,536 B over 2,424) and `build/stack-partial-sweep-unread`
(the lines renamed, 0 of 8 read).

**`fwq_deep` is a binary of its own, by measurement.** Added to `fwq`,
the sweep's code moved `fwq`'s own figures with nothing they measure
changed: the cold frame 1,328 → 1,336 B (over its model), the device's
partial updates 2,264/2,384 → 2,000/2,120 B. Under `size` (fat LTO, one
codegen unit) code added to a binary re-decides the inlining of what it
already held. The qemu harness moved to `src/qemu.rs`, shared by both,
and `fwq`'s every figure read as before the move. The same effect is why
the device tree's update reads 2,384 B through `Partial::update` in `fwq`
and 2,168 B through the generic copy in `fwq_deep`: a 216 B spread on one
frame of one tree, larger than T95.16's 40 B headroom, which is why the
refit keeps depth 3 at 2,424 B rather than fitting the sweep's lower
reading.

Not judged against a model, and since M95/T95.19 (R-i-close-8) not
printed beside one: the typed character (820 B, a dispatch), the bound
update (568 B), the chain cascade (632 B), the timer session (1,488 B, a
whole session of another tree, the clock application) and the band walk
(1,288 B, one band's paint alone). Each read `(model 1328)`, the device
tree's cold model, and the timer session read above it with the gate
green. They print `(budget only)` now and are held to the 4 KB budget;
`just stack` refuses a line printed with a model it does not judge, and
a frame or partial line printed without one (plants
`build/stack-model-beside-session`, `build/stack-frame-budget-only`).
Giving the timer session a model of its own was not done: it is a
session of frames and ticks on another tree, and one measured point
would fit any line.

### The stack, swept to depth 16 — M97/T97.16 (2026-12-05)

R-k-embedded-docs-goals-1, -2 and -3 (`docs/results-review-a24949d4.md`):
M52/T52.6's sweep stopped at depth 6 and M95/T95.19's partial sweep
measured no first frame, so both slopes were read where an intercept's
headroom still covered them. `fwq` now sweeps the cold frame and
`fwq_deep` the partial path (first frame, label change, caret shown) at
depths 3 to 16, the device tree nested in columns, on `size` under qemu
(calibration 2,032 B). Adding them moved none of `fwq`'s own figures (the
cold frame 1,328 B, the device's updates 2,384, 2,264 and 2,384 B).

| depth | cold frame | old model (512 + 272d) | partial, first frame | label change | caret shown | old partial model (2,112 + 104d) |
|---:|---:|---:|---:|---:|---:|---:|
| 3 | 1,248 B | 1,328 | 2,168 B | 2,016 B | 2,168 B | 2,424 |
| 4 | 1,552 B | 1,600 | 2,376 B | 2,088 B | 2,232 B | 2,528 |
| 5 | 1,856 B | 1,872 | 2,680 B | 2,392 B | 2,376 B | 2,632 |
| 6 | 2,160 B | 2,144 | 2,984 B | 2,696 B | 2,680 B | 2,736 |
| 7 | 2,464 B | 2,416 | 3,288 B | 3,000 B | 2,984 B | 2,840 |
| 8 | 2,768 B | 2,688 | 3,592 B | 3,304 B | 3,288 B | 2,944 |
| 9 | 3,072 B | 2,960 | 3,896 B | 3,608 B | 3,592 B | 3,048 |
| 10 | 3,376 B | 3,232 | 4,200 B | 3,912 B | 3,896 B | 3,152 |
| 11 | 3,680 B | 3,504 | 4,504 B | 4,216 B | 4,200 B | 3,256 |
| 12 | 3,984 B | 3,776 | 4,808 B | 4,520 B | 4,504 B | 3,360 |
| 13 | 4,288 B | 4,048 | 5,112 B | 4,824 B | 4,808 B | 3,464 |
| 14 | 4,592 B | 4,320 | 5,416 B | 5,128 B | 5,112 B | 3,568 |
| 15 | 4,896 B | 4,592 | 5,720 B | 5,432 B | 5,416 B | 3,672 |
| 16 | 5,144 B | 4,864 | 5,760 B | 5,472 B | 5,456 B | 3,776 |

**Red, under the old constants**, with the sweep and the new gate in
place: 43 lines over their model, the cold frame from depth 6 (2,160
against 2,144) and the partial first frame from depth 5 (2,680 against
2,632, then every update from depth 7); a 13-deep cold frame read 4,288 B
while `stack_bytes(13)` said 4,048, so `assert_stack_budget!(D13, 4096)`
compiled (-1). The least-squares slopes: cold 302.4 B a level, partial
293.7 / 289.8 / 281.2 B, against 272 and 104 (-2). -3, read only: a slope
fitted to `just stack`'s four lines before the sweep (1,248, 1,552, 1,856,
2,104 B) is 287 B against the rustdoc's 272 (the review's probe read 285
from another link layout), so the rustdoc's "272 still bounds it" was
false on the gate's own figures; reproduced.

**The fix (the owner's Q3: one constant at or above the largest measured
slope).** `STACK_BYTES_PER_LEVEL` is 304 B, the largest step any series
takes, and `PARTIAL_STACK_BYTES_PER_LEVEL` is that constant: past depth
4 the partial path grows exactly as the cold frame does, and T95.19's
104 B was the first steps' 16-208 B read as a slope. Both intercepts are
refitted with the slope, so depth 3 keeps the figure M52 and M95 judged
there: `STACK_BASE_BYTES` 512 → 416 B (the device's cold frame 1,328 B at
its model, as before) and `PARTIAL_STACK_BASE_BYTES` 2,112 → 1,512 B (2,424
B at depth 3, the device's caret at 2,384). Left at 512 and 2,112, depth 3
would have held 96 and 640 B the frames do not use, and the plants that put
a 512 B local on the partial path (`build/stack-partial-over-model`,
`build/stack-partial-sweep-over-model`) passed. Every line now fits its
model: the device's cold frame at it (0 B, as before), the cold sweep
with 80 to 136 B, and the device's caret with 40 B.

**The gate** (`scripts/check_stack.sh`): 14 cold sweep lines and 42
partial sweep lines are required and each held to its model; each
series' least-squares slope is fitted and must not exceed the model's
(printed with its largest step); a partial sweep line whose model is over
4 KB is recorded, not held to the budget, since such a tree is one the
model already refuses at 4 KB. Plant: `build/stack-slope-under-measured`
(the slope set back to 272, named by the fit).

**The stop rule did not fire.** Every in-tree `assert_stack_budget!`
holds at 304 B a level (`DeviceUi` at 2 KB, 1,328 B; the 41-level `L39`
at 16 KB, 12,880 B, and still refused at 8 KB), and the 4 KB row holds for
actual depth: a cold frame to depth 12 (4,064 B by the model, 3,984
measured) and a partial update to depth 8 (3,944 B, 3,592 measured). What
changed is how deep a tree the model admits: 13 levels at 4 KB before, 12
now; 19 for a partial update before, 8 now, and 8 is what it measures.

### The stack model per derived type — M98/T98.24 (2026-12-07)

R-m-embedded-docs-goals-1 and -2 (`docs/results-review-f0cbf519.md`; the
owner's Q1). M97/T97.16's sweep nested one shape, a column holding only
the tree below it, and that shape costs exactly the 304 B slope it was
fitted to. **A level's frame grows with its number of children**: a
column whose nested child sits between two labels grew 360 B a level,
and R7's probe measured a 12-deep tree of them at 4,424 B while
its `assert_stack_budget!` at 4,096 B compiled. The 4c slope gate fitted
`fwq`'s and `fwq_deep`'s single-child series only, so no change to a
sibling-bearing level could turn it red.

**Red, re-measured first** (`size`, qemu mps2-an386, calibration 2,032 B;
a probe nesting the fixture's `Ui` over each shape, depths 4-16): under
the one-slope model (416 + 304 a level) a three-child column read 4,496 B
at depth 12 against 4,064, a two-child one 4,280, a sixteen-child one
6,840 at depth 12 and 7,464 at 13 against 4,368. The fitted slopes:

| shape, children | 1 | 2 | 3 | 4 | 8 | 16 | 32 |
|---|---:|---:|---:|---:|---:|---:|---:|
| column or row, B a level | 304 | 336 | 360 | 376 | 456 | 616-624 | 856 |
| `stack`, B a level | 240 | | 264 | | 288 | 288-296 | |
| `wrap`, B a level | 232 | | 280 | | 288 | 288 | |
| `grid`, B a level | | | 264 | | 264 | 280 | |

A derived enum of two variants 176 B a level; hand-written containers
`Card` 208, `ScrollView` 296, `Glass` 200, `Labelled` 296, `Pin` 232,
`Pop` 192, `PullToRefresh` 208, `Tooltip` 80, `SplitPane` 240, `PaneGrid`
264, `AppBar` 288 (a closed `Popup`, `Modal` or `Collapsible` lays out
nothing below it, so theirs read 0; they are priced as wrappers). Leaves
measured as trees of their own: the leaf tier from 80 B (`Spacer`) to
624 B (`TextArea`); with `alloc`, `Selectable` 792 B, `NumberInput` 740 B,
`RichTextEditor` 1,152 B, every other widget under 640 B (`TextArea`,
the largest of the rest). A partial update grows by the same bytes a
level as a cold frame on every shape swept (column 1, 3, 8; row 3).

**The model** (`fulgurite::desc`): `Widget::STACK`, required on every
impl, is a subtree's cost beyond `STACK_BASE_BYTES` (416 B, kept), and a
level's cost is its own plus the largest child's. A derived row or column
costs 288 + 24 B a child; a derived `stack`, `wrap`, `grid` or enum 288 +
2 B a child or variant; a hand-written container 304 B over its largest
child; a leaf 240 B (the largest leaf measured, 224 B over the base, plus
16), and the three that measured more declare theirs (`Selectable` 400,
`NumberInput` 352, `RichTextEditor` 752). 288 + 24k meets the two- and
three-child levels exactly and bounds 1 to 32 children. The partial
path's intercept is refitted with the levels, 1,512 → 1,344 B, which keeps
the device's partial update at 2,424 B by the model (2,384 measured).

**The gate** (`scripts/check_stack.sh`, `just stack`): `fwq` sweeps twelve
series at depths 3-16 (columns with 1, 2, 4, 8 and 16 children, a row,
`stack`, `wrap` and `grid` with three, a two-variant enum, `Card`,
`ScrollView`) and `fwq_deep` the partial path on four (columns with 1, 3
and 8, a row with 3); every line is held to `tree_stack_bytes` or
`partial_tree_stack_bytes` of its own tree, and each series' fitted slope
to its model's, printed with the shape, the child count and the least
room. Measured now, every series fits: the cold sweep's least room is
224 B on every shape (at depth 3, the leaf's headroom), the fits 173.9
(enum) to 618.9 (sixteen children) against model slopes 292 to 672; the
partial sweep's least room is 272 B. The device's cold frame is
1,328 B against 1,496 B by the model. Plants:
`build/stack-sibling-level-local` (a 64 B local on a derived level with
siblings only, folded away on a one-child level: red on the two-child
column at depth 5, 2,176 B against 2,144) and
`build/stack-slope-under-measured` (the per-child term 24 → 8: red on the
sixteen-child column's fit, 618.9 against 416).

**The stop rule did not fire.** Every in-tree `assert_stack_budget!`
holds: `DeviceUi` at 2 KB (1,496 B by the model), `pass_stack_budget_shallow`'s
41-level `L39` at 16 KB (14,072 B) and still refused at 8 KB. The 4 KB row
holds for what the model admits: the fixture's tree in single-child
columns to depth 11 (3,968 B by the model, 3,680 measured), in
three-child rows to depth 10 (3,992 B, 3,768 measured), and the device's
partial update in single-child columns to depth 8. R7's twelve-deep row tree is refused
at 4 KB now (4,712 B by the model; 4,488 measured on the same shape in
`fwq`). No budget moved. **The limit**: the alloc-tier leaves were
measured once, by a probe outside the tree (the fixture's firmwares
refuse an allocator), and the gate sweeps the leaf tier; a std-only
widget (`MenuBar`, `Video`) is priced by the model's terms and never
measured, since no firmware can hold one.

### `Option` and `Either`, priced by what they cost — M100/T100.18 (2026-12-11)

R-o-embedded-docs-goals-1 (`docs/results-review-fc924cb5.md`). M98's
sweep held neither, and both are hand-written containers of the leaf
tier: `Option<W>` declared `W::STACK`, 0 B of its own, and `Either` a
wrapper's 304 B.

**Red at the base** (`size`, qemu mps2-an386, calibration 2,032 B; `fwq`
sweeping two new series, a column `{a: Label, inner: Option<T>, b:
Label}` built `Some`, and an `Either<T, Label>` nest): the `Option` series
ran over its model from depth 9 (3,648 B against 3,632) to 16 (6,376
against 6,152), and its fit was 397.9 B a level against the model's 360
(largest step 400); on `release` 366.9 (step 376). The `Either` nest
fitted 54.2 B a level (step 56) on `size` and 82.2 (step 128) on
`release`, against a model slope of 304. R9's probe read the same
over-pricing in a column holding an `Either`: 4,656 B at depth 21
against 7,448.

**The terms** (`fulgurite::desc`): `OPTION_STACK_BYTES`, 48 B over `W`'s
(the largest step over the column's on either profile, 40 B, plus 8; the
wrapper's 304 would over-price by 264 B a level, past the 224 B the other
series keep as room), and `EITHER_STACK_BYTES`, 128 B over the larger
branch's (the largest step either profile showed when it was chosen;
re-run with the other series added, `release`'s Either nest stepped once
by 256 B and still sat 144 B under the model at every depth, fit 50.5).
After them, on `size`: `Option` fits 397.9 against 408 with 224 B of least
room, `Either` 54.2 against 128; the device's cold frame is unchanged
(1,328 B, model 1,496).

**The list is held to the source**: `fwq` sweeps twenty-one series now,
the twelve above, `Option`, `Either` and the seven other hand-written
containers the leaf tier can build (`Glass` 198.2 B a level, `Labelled`
294.9, `Pin` 230.2, `Pop` 190.2, `PullToRefresh` 207.5, `Tooltip` 81.1,
`AppBar` 287.3, every one under its 304 B model on `size`).
`tools/source-index/tests/stack_series.rs` (`just scans`) finds every
hand-written `impl Widget` whose `STACK` names another type's, 24 of them,
and asks each for a `series!` or a `// stack series:` reason on its impl;
13 carry a reason (the `alloc` and `std` tiers, which no firmware can
hold, and a closed `Popup` or veil, which lays out nothing below it). The
seven are swept on optimised builds only: with them the dev build
overflows the harness's 4 MB. On `release`, which the model does not
claim (M96/T96.18), `Labelled` runs over it from depth 10 (5,552 B
against 5,424 at 16; fit 322.8 against 304): recorded, not gated. Plants:
`build/stack-option-term-reverted` (red on the `Option` fit, model slope
360) and `build/stack-series-card-dropped` (red on `Card` by name).

## Wrapper tables — M92/T92.91 (2026-11-19)

A hand-written wrapper (`ScrollView<W>`, `Card<W>`, `Glass<W>`, eleven
more, and the core's `Either`) builds its node table and its seed table
in arrays of a fixed length, 256 for most, because inside a generic impl
an array cannot be sized from the content's `NODE_COUNT`. R-g-trait-1
estimated the cost at 13 KB of flash per distinct instantiation. No
firmware held a wrapper, so nothing had measured it.

Four binaries of `fixtures/embedded` (`src/bin/firmware_wrap_*.rs`),
each the paint-only firmware's tree, cascaded and painted once, on the
gated `size` profile. An entry is 52 B on the target (a `NodeDesc` of 32
and a `Seed` of 20), which the fixture asserts:

| binary | `.rodata`, padded | over the control | `.rodata`, fitted | over the control |
|---|---:|---:|---:|---:|
| the control: the tree and two labels | 13,208 | | 13,208 | |
| those labels in a `ScrollView` and on a `Card`, as fields | 13,344 | +136 | 13,344 | +136 |
| the control inside a `ScrollView`, as the tree | 25,808 | **+12,600** | 13,328 | **+120** |
| the control on a `Card`, as the tree | 25,820 | **+12,612** | 13,340 | **+132** |

**The cost was real and narrower than estimated.** A wrapper that is a
field of a derived struct never paid: its table is spliced into the
struct's exact one at compile time and the padded array is not emitted.
A wrapper whose own tables a pass reads paid all of it: a tree's root,
here, and a repeater's or a list's row template on the tiers that have
one. For a root that is 12,600 B for 15 entries that need 780.

**Fitted, a root wrapper costs 120 B**: its 15 entries live in an array
of 16 (`fulgurite::widget::Fitted`; `docs/either-reopened.md`, "Fitted
tables", has the mechanism). `.text` did not move in any of the four.
The bound `scripts/wrapper_tables.sh` holds, in `just firmware`, is the
task's: a root wrapper adds at most twice its entries, 1,560 B. With
`Fitted` handing the padded slices back it reads 12,600 B and fails.

**A generic derived struct, M92/T92.98.** The derive accepts a generic
struct and builds its tables the wrappers' way: padded to 256 entries,
published fitted. A fifth binary, `firmware_wrap_root_generic`, is the
control's tree node for node as `WrapGeneric<Ui>`, as the tree's root:

| binary | `.rodata` | over the control |
|---|---:|---:|
| the control, derived concrete | 13,208 | |
| the control as a generic derived struct, as the tree | 13,216 | **+8** |

Its 14 entries sit on the ladder's rung of 14, so the 8 B is not table.
The bound the script holds is T92.98's kill, K4 (550 B) per generic
instantiation. With the derive publishing its padded slices the row
reads +12,600 B and fails. `.text` is 244 B above the control's (21,338
against 21,094): the same passes, instantiated for a generic type. That
difference was not attributed further; with it the instantiation costs
252 B, under K4.

The same on the host, from `fixtures/binsize`'s `wrap_*` binaries, as a
record (a seed holds a function pointer, so on a position-independent
host its table is relocated data):

| two wrappers | `.rodata`, padded | `.data.rel.ro`, padded | `.rodata`, fitted | `.data.rel.ro`, fitted |
|---|---:|---:|---:|---:|
| as fields | +256 | +184 | +256 | +184 |
| as two repeaters' row templates | +12,584 | +16,552 | +384 | +296 |

## The profile a consumer ships — M92/T92.2 (2026-11-17)

**When this section was written, every figure above it, the 80 KB
ceiling, K4 and the stack row were on Cargo's default release profile**:
opt-level 3, no LTO, 16 codegen units. No device ships that, and the review said so three times
(R-g-mem-5, R-g-emb-9, R-g-deps-2, `docs/results-review-d06e7bec.md`).
The root manifest now carries two profiles a consumer can copy, `size`
(opt-level "z", fat LTO, one codegen unit, `panic = "abort"`) and `speed`
(the same at opt-level 3), and `just profile-sizes`
(`scripts/profile_sizes.sh`) builds everything under all three. Measured
2026-11-17 at `11becefa`, each binary really built and linked under the
profile named.

**The gates judged the `release` column through M92's group 0, and
judge the `size` column since 2026-11-18** (D15; "The size profile is
the gated one" above). `scripts/lib/firmware.sh` reads
`FULGURITE_FIRMWARE_PROFILE`; unset, it builds `size`.

### The four firmwares

`.text`, in bytes, `thumbv7em-none-eabihf`:

| binary | `release` (gated through group 0) | `size` (gated since D15) | `speed` |
|---|---:|---:|---:|
| `firmware` | 31,770 | **17,092** (−46.2%) | 29,500 (−7.1%) |
| `firmware_interactive` | 64,504 | **36,992** (−42.7%) | 60,154 (−6.7%) |
| `firmware_bind` | 35,070 | **19,676** (−43.9%) | 33,832 (−3.5%) |
| `firmware_cascade` | 33,962 | **19,058** (−43.9%) | 30,958 (−8.8%) |

`.rodata`, in bytes:

| binary | `release` | `size` | `speed` |
|---|---:|---:|---:|
| `firmware` | 13,336 | 12,200 | 12,132 |
| `firmware_interactive` | 21,862 | 16,980 | 16,916 |
| `firmware_bind` | 13,936 | 12,880 | 12,808 |
| `firmware_cascade` | 14,124 | 13,016 | 12,944 |

The `release` column is this commit's build, 76 B above the 31,694 B
the headline table carried then and the M91 table's 64,428 B, inside
the gate's 1%.
M38's one earlier reading of this lever (`docs/results-deep-review.md`,
R11's "Profile matrix": 12,848 B, −52%, for the paint-only firmware) was
of a smaller firmware; the saving today is 46%.

**opt-level "s" was measured and not chosen**: with the same LTO, codegen
unit and panic settings it gives 20,490 / 43,650 / 23,338 / 22,390 B for
the four, which is 6.7 KB more than "z" on `firmware_interactive` (−32.3%
against `release`, where "z" is −42.7%). What "z" costs in speed on the
device is not measured: no firmware arm times a frame (T92.49's embedded
arm is the first that could).

### The stack, under each

`just stack` with `FULGURITE_FIRMWARE_PROFILE` set, `fwq` under qemu,
`Device`'s tree at depth 3, bytes. The calibration read 2,032 B for the
2,000 B local under all three:

| call | `release` (gated through group 0) | `size` (gated since D15) | `speed` | model |
|---|---:|---:|---:|---:|
| cold frame | 1,296 | 1,224 | 1,072 | 1,328 |
| warm frame | 1,160 | 1,072 | 936 | 1,328 |
| typed character | 564 | 420 | 372 | — |
| bound update | 544 | 536 | 512 | — |
| sweep, depth 6, cold frame | 2,072 | 1,984 | 1,600 | 2,144 |

Every figure was under the model and under 4 KB in all three at T92.2,
so the model `stack_bytes` and the 4 KB budget held on the `size`
profile as they stood. **On `release` they no longer do** (below). R-g-emb-9 expected the stack to move "in an unknown
direction"; it falls under both LTO profiles.

**The `release` cold frame is 1,296 B, not the 1,216 B the headline row
carried since the T85.1 fix** (2026-10-06). `just stack` holds a frame
to the model (1,328 B) and to 4 KB, not to the headline, so 80 B of
drift across M87 to M91 passed in silence and 32 B are left under the
model. The headline row is corrected in this commit; which task spent
the 80 B was not bisected.

**Re-measured 2026-12-04 — M96/T96.18 (R-j-embedded-1, the owner's
Q1).** `stack_bytes`' rustdoc said the model held "in a release build",
and `just stack` judged it on `size` alone. On Cargo's `release` the
frames now run over it, by more at each depth (about 296 B a level
against the model's 272). The claim is narrowed to `size`, D15's
shipping profile (the rustdoc of `stack_bytes`, `partial_stack_bytes`
and `assert_stack_budget!`, the README and the book), and `release` is
recorded here, not gated. `FULGURITE_FIRMWARE_PROFILE=release
./scripts/check_stack.sh` exits 1 on these lines, and the gated run on
`size` exits 0:

| call | `release` | `size` (gated) | model |
|---|---:|---:|---:|
| cold frame | **1,344** | 1,328 | 1,328 |
| warm frame | 1,160 | 1,160 | 1,328 |
| typed character | 780 | 828 | — |
| bound update | 552 | 568 | — |
| sweep, depth 3, cold frame | 1,328 | 1,248 | 1,328 |
| sweep, depth 4, cold frame | 1,584 | 1,552 | 1,600 |
| sweep, depth 5, cold frame | **1,880** | 1,856 | 1,872 |
| sweep, depth 6, cold frame | **2,176** | 2,104 | 2,144 |
| partial sweep, depth 6, label change | **2,808** | 2,432 | 2,736 (partial model) |

Bold is over its model. Every figure is under 4 KB on both.

### What T92.40's symbols are worth under LTO

T92.40 (R-g-emb-3) removes panic formatting that `firmware_interactive`
links through a `str` slice's panic path. Its three symbols and
`Formatter::pad`, by `nm`, in bytes (symbol count in brackets):

| symbol | `release` | `size` | `speed` |
|---|---:|---:|---:|
| `core::str::slice_error_fail` (and its `_rt`) | 1,114 (2) | 52 (2) | 132 (2) |
| `core::unicode::printable::is_printable` | 720 (1) | 0 (0) | 0 (0) |
| `char::escape_debug_ext` | 490 (1) | 0 (0) | 0 (0) |
| `core::fmt::Formatter::pad` | 470 (1) | 0 (0) | 0 (0) |
| the four together | 2,794 | 52 | 132 |
| every `core::` and panic code symbol | 9,644 (38) | 3,244 (34) | 5,106 (22) |

**With LTO and `panic = "abort"` the formatting is already gone.** The
fixture's panic handler ignores its `PanicInfo`, so once the linker sees
the whole program the message is never formatted and what remains of
`slice_error_fail` is two stubs. A missing symbol can be an inlined
function (this document's own M46 lesson), so the count alone does not
show it. `.rodata` does: `firmware_interactive` loses 4,882 B of it
under `size`, which is where `is_printable`'s tables live, and the
other three binaries lose about 1.1 KB each. So T92.40 is worth about
2.8 KB of `.text` on the `release` column and at most 52 B on the `size`
column. Its bound-0 class would be red on `slice_error_fail` under
either profile.

**Built 2026-11-19 (T92.40).** `scripts/check_text.sh` forbids the three
symbols in every firmware, counted in both builds, and was red on
`firmware_interactive` at 6 (4 in the `release` build, 2 stubs in the
`size` one). The symbol diff named two callers, both in the widgets
crate's `edit.rs`: `prev_boundary` and `printable`. With its range
slices read through `str::get`, `firmware_interactive` measures, by
`just firmware-delta` on each profile:

| | `.text` before | after | Δ | `.rodata` Δ |
|---|---:|---:|---:|---:|
| `size` (gated) | 36,906 | 36,766 | −140 | 0 |
| `release` | 64,612 | 61,014 | −3,598 | −2,794 |

The other four firmwares move by 0 B on both. The gated column gains
140 B, which is more than the 52 B the two stubs measured: the callers'
own bounds checks went with them. The `release` column gains 6.4 KB of
flash with the tables, which is what a device pays whose handler prints
its message. `Formatter::pad` is still linked (4 symbols over both
builds), reached from `Display` for a `&str`, and is printed by the gate
as a record.

### The desktop: `fixtures/binsize` and `examples/minimal`

Each built alone (`-p`), x86-64 Linux, bytes. "File" is the binary after
`strip`:

| binary | | `release` | `size` | `speed` |
|---|---|---:|---:|---:|
| `fixtures/binsize` | `.text` | 299,344 | 253,756 (−15.2%) | 280,492 (−6.3%) |
| | file | 441,032 | 357,680 (−18.9%) | 384,064 (−12.9%) |
| `examples/minimal` | `.text` | 2,482,742 | 1,415,398 (−43.0%) | 2,092,326 (−15.7%) |
| | file | 3,732,648 | 2,092,640 (−43.9%) | 2,712,712 (−27.3%) |

The `examples/minimal` rows were re-measured on 2026-11-19, when
M92/T92.20 took the Adwaita decoration stack and KMS out of the window
crate's default set (`docs/results-consumers.md`, "The windowing sets",
has what each cost). Before it they read 2,859,238 / 1,715,174 /
2,445,910 B of `.text` and 4,219,240 / 2,495,608 / 3,147,720 B stripped.

**The bundled face** (M92/T92.10, D2: the shell's `bundled-font`
feature, off by default, forwarded by the window crate). `examples/minimal`
built `--release --features fulgurite-winit/bundled-font` against the
same build without it, at T92.10's commit:

| `examples/minimal`, `release` | without | with `bundled-font` | delta |
|---|---:|---:|---:|
| `.rodata` | 310,624 | 1,070,336 | **+759,712** |
| `.text` | 2,868,598 | 2,868,902 | +304 |
| file, stripped | 4,235,496 | 4,995,600 | **+760,104** |

The face is DejaVu Sans, 759,720 B on disk
(`crates/fulgurite-shell/tests/fonts/`, with its licence, which permits
redistribution). It is read-only data: a window that finds a system
face never touches the pages.

The `speed` profile is `benches-competitive/Cargo.toml`'s
`[profile.release]` line for line (opt-level 3, LTO, one codegen unit,
stripped, abort), so the size column of `docs/results-competitive.md`
is a `speed`-profile figure and the two documents no longer measure the
desktop under different rules without saying so. That document's own
figure is re-measured by T92.1, not here.

**The desktop size is gated now** (R-g-mem-11).
`scripts/check_minimal_size.sh`, in `just release-window-shape`, builds
`examples/minimal` in release, alone, and holds its `.text` to 2% of
this row, either way:

| | headline |
|---|---:|
| `examples/minimal` `.text` | **2,906,822 B** |

The row was 2,811,158 B at M82/T82.7 and 2,828,326 B at M89
(`docs/results-paint-vocabulary.md`, `docs/results-windows.md`), each
printed by a step that judged something else, and 2,859,238 B when the
gate was written. **It moved by −376,496 B (−13.17%) at M92/T92.20**, and
the gate fired on it as it should: the default windowing set lost the
Adwaita decoration stack and softbuffer's KMS presenter (decision D7).
The same binary with both back on is 2,887,366 B at that commit, so the
change is the features and nothing else. **And by −38,256 B (−1.54%) at
M92/T92.25**, inside the tolerance, so the gate did not fire and the row
was moved by hand: the six test hooks left the default window
(R-g-api-14), and with them the headless shot's copy of the frame path.
2,487,862 B before that commit and 2,449,606 B after, the same build
with `fulgurite-winit/test-hooks` 2,492,790 B. **And by +398,400 B
(+16.26%) on 2026-11-20**, when the owner put the Adwaita decoration
stack back in the default (D7 reversed, `docs/results-consumers.md`); the
gate fired on it as it should, and the row was moved. **And by +58,816 B (+2.07%) on 2026-12-01, at M64b's close** (`9d35289c`), where the gate fired: M62 to M64a had moved it +51,232 B in steps inside the tolerance (2,899,238 B at M64a's close, `81b6af26`, +1.80%), and M64b's +7,584 B crossed it -- T64.12's decorated text run and its font metrics +6,016 B, T64.15's row looks +2,144 B, the shell dropping `transitions` (T64.13) −768 B, the rest under 1 KB each, each measured at its own commit. At that commit the largest code symbols by crate are `core` 450,410, `alloc` 368,810, `smallvec` 358,284, `winit` 346,972, `std` 254,969, `wayland_client` 189,215, `tiny_skia` 166,758, `fulgurite_shell` 132,976, `fulgurite` 110,034 and `x11rb_protocol` 106,601 (the table below is M92/T92.20's). Shown red by its plant
(`scripts/selftest/plants/build/minimal-size-a11y.sh`): with
`fulgurite-winit/a11y` in minimal's manifest `.text` is 5,772,950 B,
+2,913,712 B (+101.91%) against the headline of its day, and the gate
fails by name. When it fires it
prints the code symbols by crate. At this commit, the ten largest, by
the first crate each demangled name mentions (coarse: a
`core::ptr::drop_in_place<winit::…>` counts for `core`):

| crate | bytes of code symbols |
|---|---:|
| `core` | 429,390 |
| `alloc` | 347,637 |
| `winit` | 347,029 |
| `smallvec` | 330,044 |
| `std` | 237,445 |
| `wayland_client` | 186,578 |
| `fulgurite_shell` | 126,074 |
| `x11rb_protocol` | 106,601 |
| `x11_dl` | 85,396 |
| `x11rb` | 79,241 |

The framework's own three crates (`fulgurite`, `fulgurite_shell`,
`fulgurite_winit`) are 253,379 B of the 2.48 MB by that count. (Taken at
M92/T92.20. Before it `tiny_skia`, the decoration stack's rasteriser,
was seventh at 166,758 B and `ttf_parser` ninth at 112,022 B; neither is
in the ten now.)

### The proposed size-profile budget (D15) — taken, 2026-11-18

This section proposed the ceiling, K4, the headline and the two-build
form of the symbol checks. The owner took it as recommended and the
gates switched on 2026-11-18; "The size profile is the gated one", under
the headline, is where the budget is defined now and what the switch
measured. The proposal's arithmetic is repeated there, not here.

## The first measurement — 2026-09-05 (history)

The table as first recorded. Its "now" annotations were dropped when the
headline above replaced them; the rows in between live in the dated
sections below.

| | Threshold | Measured 2026-09-05 | |
|---|---:|---:|---|
| `.text` | ≤ 64 KB | 20,524 B (20.0 KB) | pass, at 31% of budget |
| `.bss` + `.data` | zero framework symbols | 1 symbol, 4 B, exempted | pass — the only static is the fixture's own harness |
| `.rodata` | — | 12,940 B | of which 9,010 B is the font face (T13.7) |
| Flash, total | ≤ 512 KB | 33,677 B (32.9 KB) | 6.4% of the part |
| RAM, 100 nodes | ≤ 24 KB | 14.5 KB state + style | pass; widget structs are the app's, below |
| Stack, actual depth | ≤ 4 KB | 816 B at depth 3 | pass, and asserted at compile time since 2026-09-07 |
| `f64` in the frame path | zero | zero | the only `f64` is `observe`'s accesskit call, which needs `std` |
| Fixture builds and runs | yes | yes | links for the target; runs on the host with an aborting allocator |

Every threshold met. Three things worth more than the pass.

### One `f32::clamp` cost 26.5 KB — 44% of the firmware

The first link was **43,224 B of `.text`**, and a third of it was
`core::num::flt2dec` — the float *formatting* machinery, in a GUI that
formats no floats. The panic string in the binary named the culprit:
`f32::clamp` panics when `lo > hi` or a bound is NaN, and its message
formats a float.

`fulgurite::num::clamp` replaces it at all nine call sites — one of
them `Constraints::clamp`, which runs for every node of every frame:

| | before | after | |
|---|---:|---:|---|
| `.text` | 43,224 B | **20,524 B** | −52.5% |
| `.rodata` | 16,736 B | **12,940 B** | −22.7% |
| total | 60,173 B | **33,677 B** | **−26,496 B** |

The replacement matches `f32::clamp` everywhere `f32::clamp` returns,
NaN included; where `f32::clamp` panics it is total instead, which is
the better failure for a frame loop. **This is the finding that
justifies the task**: it is invisible on a desktop, where 26 KB is
nothing and nobody links for a 512 KB part, and no amount of
`cargo check` would have shown it.

**Gated by a count since M52/T52.2** (R11-F1). Until then the only thing
that could catch a return of this was the `.text` ceiling, and a
paint-only firmware stays under it with the 26.5 KB back in (the review
measured 48,720 of 65,536, exit 0). `scripts/check_text.sh` counts
`core::num::flt2dec` and `core::fmt::float` symbols, bound 0, in every
binary: the same `f32::clamp` edit gives **18** in each, and the
cascade-only binary's `.text` (64,840 B) is still under the ceiling
while its count is red. Formatting one `f32` with `Display` gives 17.
Soft `f64` is a separate count (the `__aeabi_d*`, `__*df*` and
`__aeabi_*2d` names, demangled `compiler_builtins` paths included): an
`f64` round-trip in `Constraints::clamp` gives **6**. Both are planted
for re-runs (`scripts/selftest/plants/build/text-float-fmt.sh`,
`text-soft-f64.sh`).

### Re-measured 2026-09-10 — and the ceiling is a gate now

**The 2026-09-05 figure above drifted 9.4% and nothing noticed**, because
the `≤ 64 KB` threshold was stated in this document and enforced by
nothing. `scripts/check_bss.sh` has held `.bss` since 2026-09-07; there
was no equivalent for `.text`. There is now —
`scripts/check_text.sh`, in `just thumb` beside the `.bss` gate — and it
prints the measurement next to the ceiling rather than only "pass", so a
closing margin is visible in the output.

Found while measuring something else: whether growing `Style` by 4 bytes
would cost the embedded profile anything (`docs/plan-glass.md`'s T18.7
question). It does not — but the baseline it was measured against turned
out not to match this file.

| | `.text` | Δ | of the 64 KB ceiling |
|---|---:|---:|---:|
| 2026-09-05, T13.9 | 20,524 | — | 31.3% |
| end of M15 (`8109ad2`) | 21,970 | **+1,446** | 33.5% |
| end of M16 (`959cf2c`) | 22,458 | **+488** | 34.3% |
| end of M17 (`59a45ef`) | 22,458 | **0** | 34.3% |
| 2026-09-10 | 22,458 | | 34.3% |
| M18 + M19 (`ee220cb`…`f02c5cb`) | **22,606** | **+148** | **34.5%** |

`.rodata` moved 12,940 → 13,016 (+76) and flash total 33,677 → 35,691
over the same span. `.bss` is unchanged at one exempted 4-byte symbol,
and the per-node RAM figures below are unchanged — `NodeState` is still
76 B and `Style` still 72 B, both still `const`-asserted.

**M18 and M19 together cost 148 bytes** — `Damage`'s region set, the
`Cmd::Glass` arm in `hash_into`, and `display::glass_source`. The blur
itself is not there at all: it lives in `fulgurite-shell`, which an
embedded profile does not link, so a part that cannot render a backdrop
filter pays for the command's *identity* and nothing else. `.rodata`
moved 13,016 → 13,032 and `.bss` is unchanged at one exempted 4-byte
symbol. That is T19.6, and the claim it was there to check.

**M17 cost the firmware exactly nothing**, which is the tiering claim
holding up under measurement rather than in argument: T17.0–T17.5 landed
entirely in `fulgurite-shell`, which an embedded profile does not
link. M14 and M15 together account for three quarters of the growth
(+1,446) and M16 for the rest (+488) — the core gained `Cmd::Line`,
`Cmd::Gradient`, `Cmd::Image`, overlays, popups, the focus ring and the
cursor in M15, and invalidation and paint-side culling in M16. Not
attributed below the milestone; the per-milestone split is what the gate
needs and what a reader can act on.

**What growing `Style` would cost, since it was measured here** (probe
applied and reverted, 2026-09-10):

| `Style` | `.text` | Δ flash | RAM/node | 100 nodes |
|---|---:|---:|---:|---:|
| 72 B (today) | 22,458 | — | 148 B | 14.5 KB |
| 76 B (+1 `f32`) | 22,494 | +36 | 152 B | 15.2 KB |
| 92 B (+20 B, a full glass parameter set) | 22,694 | +236 | 168 B | 16.4 KB |

Frame time at 10 000 nodes was unaffected in either direction — four
runs each, min-of-150, distributions fully overlapping (rebuild
5,202–5,442 µs baseline against 5,169–5,460 µs at 76 B). The cost of a
per-node field on this profile is RAM per node, not flash and not
frame time.

### Re-measured 2026-09-15 — the fixture holds toggles now

**The baseline had drifted again**: the linked `.text` was **21,278 B**,
not the 22,606 recorded above, and `.rodata` 12,704. Not attributed —
M20 to M24 landed between the two measurements.

Then M25/T25.1 added one `CheckBox`, one `Radio` and one `Switch` to the
fixture's tree, because M25's pilot migrates `Toggle` and stops on a
flash threshold, and the firmware linked **zero** Toggle symbols — so
that threshold would have measured a binary the pilot's code could not
reach (`docs/plan-appearance.md` §5):

| | `.text` | `.rodata` | total | Toggle symbols |
|---|---:|---:|---:|---:|
| before, 8 nodes | 21,278 | 12,704 | 34,199 | 0 |
| with three toggles, 11 nodes | **26,252** | 12,752 | 39,221 | 3 |

**Three toggle shapes cost 4,974 B of `.text`**, 7.6% of the ceiling.
Each `SHAPE` is its own instantiation (`docs/results-monomorphization.md`).
`scripts/check_text.sh` now fails when no Toggle is linked, verified by
removing the three fields: the fixture still compiled and the script
exited 1 naming the missing code. The fixture's `Ui` is 1,104 B on the
target and asserted there; M25's own figures are in
`docs/results-appearance.md`.

### Target sizes, asserted rather than remembered

Measured on `thumbv7em-none-eabihf` and held by `const` assertions in
`fixtures/embedded/src/lib.rs`, so the build fails if a field is added
rather than the budget quietly drifting — which is what happened to
these figures once already (see the 72/64 correction below).

- `NodeState` **76 B**, `Style` **72 B** → **148 B per node** of RAM.
  100 nodes = 14.5 KB.
- `NodeDesc` **32 B on the target**, against 48 on a 64-bit host, as
  this file predicted. It is `const` data in flash, not RAM.
- The fixture's `Ui` is **1,064 B** for 8 nodes — but **768 B of that is
  one `InlineClusters<64>`**, at 12 B per cluster. The
  `TextBuffer::Clusters` pairing takes one cluster per byte, which is
  the correct worst case and an expensive one: an embedded app with a
  text field should size `InlineText<N>` to the field, not to a round
  number.

### `.bss` is zero symbols now, not two kilobytes

The old threshold was `≤ 2 KB` and measured 0 — **a bound nothing had
approached, which tells a reader nothing**. What it was standing in for
is a shape rather than a size: this framework has no hidden global
state, no allocator arena, no lazily-initialised registry, no static
caches. The day that stops being true is the day the number matters,
and 2 KB of headroom would have hidden it.

So it is **zero framework symbols**, with `scripts/bss.allow` naming
what is allowed and arguing for it. `scripts/check_bss.sh` enforces it
against a linked binary in `just check`, and was verified by injecting
a framework static the frame path writes — it names the offender and
exits 1.

**Making the check honest exposed a defect in the fixture.** `SINK`, the
static `firmware.rs` parks the frame checksum in "so the whole frame
cannot be optimized away as dead", **had no symbol in the linked
binary at all**: as a private static never read, LLVM removed the store.
The frame survived on panic paths instead — true by accident, which is
the worst way for a published number to be true. It is `#[no_mangle]
pub` now, the guard does what its comment says, and it is the one
exemption on the list.

Confirmed separately that the measured `.text` is not dead code:
removing the `frame()` call collapses it from 21,946 B to **1,438 B**.

### The stack budget is enforced now, not just recorded

Until 2026-09-07 this row was a threshold nobody checked: the number was
written down, the depth was measured once by hand, and the two were
never connected. `desc::stack_bytes(depth)` connects them, and
`fixtures/embedded` asserts it **at compile time** against the tree that
actually has to fit — 816 B at depth 3, verified by re-injection
(lowering the bound to 512 fails the build).

**A depth backstop since M52/T52.6, and not the measurement.** The 816 B
was the model's output, reported here as measured; the real release frame
was 1,192 B, and a widget whose own frame grows leaves this assert green.
`just stack` measures under qemu, and the model gained an intercept
fitted from its sweep ("The stack, measured", above).

Against a tree's **actual** `DEPTH`, not `MAX_DEPTH`. Those are
different numbers, and conflating them is the mistake the next section
describes.

**The fixture's, not every firmware's** (M94/T94.23, R-h-embedded-2, D4).
The assert lives in `fixtures/embedded`'s `sizes`, so a consumer's
firmware got no stack check at all: a 40-deep tree, 11,664 B by the
model, built for thumb. A firmware opts in by name since then,
`fulgurite::assert_stack_budget!(Ui, 8 * 1024)`, and the book no longer
says a tree too deep for the stack does not compile.
`crates/fulgurite-macros/tests/ui/fail_stack_budget_40_deep.rs` holds the
refusal and `pass_stack_budget_shallow.rs` the acceptance.

### `MAX_DEPTH` stays 64, and the reason is a measurement

T13.0 said the embedded profile "lowers the cap 64 → 24". It does not,
because `MAX_DEPTH` is a **compile-time assertion with no runtime
cost** — the derive checks `DEPTH <= MAX_DEPTH` and nothing allocates
against it. Lowering it would only reject trees, and would reject them
on desktop too. What is true is the budget: at T13.0's 256–272 B per
level, 64 levels would be ~17 KB against an 8 KB stack, so an embedded
app should stay under ~30 deep. Every real tree here is 4–5.

## What is already known, 2026-09-04

Not results, just the starting position, measured while planning M10:

- The core is **9 `std::` references** from building without `std`.
- **`NodeState` is 76 B, `Style` 72 B, `NodeDesc` 48 B** — measured
  here with `size_of` on x86-64, default features, 2026-09-04. A
  200-node tree is therefore **29.6 KB** of state and style, before any
  display list or the widget structs themselves.

  Corrected the same day: this file first said 72/64/48 and cited
  `docs/results-frame-cost.md`, **which contains neither figure**. The
  numbers pre-dated C6, which added `pressed`, `hovered` and `focused`
  to `NodeState`. `scripts/check_doc_paths.sh` passed throughout,
  because it verifies a cited file *exists* and not that it says the
  thing — which is the gap in AGENT.md's numbers-stated-once rule that
  this correction exists to record.

- **`NodeDesc` is 48 B only on a 64-bit host, and only without
  `observe`.** It holds a `&'static str` and a `&'static [&'static str]`,
  so it is ~32 B on a 32-bit target; `observe` grows it to 72 B
  (`crates/fulgurite-agent/Cargo.toml`). The profile this document
  is about is the 32-bit, no-`observe` one, so **sizes must be
  re-measured on the target** rather than carried over from here.

- **The widget structs are a third resident array** and no earlier
  version of this file counted them. They are not free: a `Label` is
  larger than a `Fixed`, and the per-node budget is state + style +
  struct, not state + style.
- The alloc-free path **half** exists. `pass::layout`/`paint`/`hit_test`
  take slices, and the tests own `[NodeState; N]` arrays directly. But
  there are **zero** `[Style; N]` array literals in the workspace: all
  84 sites call `pass::default_styles`, which returns a `Vec`. There is
  no non-allocating way to construct a style array today, and adding
  one is part of the milestone rather than a starting position.

~~Until the first three bullets have numbers, the claim "zero
allocation, the microcontroller profile" remains **unproven** and should
be written as an intention wherever it appears.~~ **Measured 2026-09-05,
above.** The claim is now a number and may be written as one.

One correction to the starting position, since it was wrong in a way
worth recording: it said "there are **zero** `[Style; N]` array literals
in the workspace: all 84 sites call `pass::default_styles`". True when
written; `pass::default_styles_into` (T13.3) is what changed it, and the
embedded fixture is the first caller to own its style array.

One figure that is not a measurement of this framework but sets every
budget here: a 320×240 16 bpp **framebuffer is 150 KB**, and a full
frame over a 40 MHz SPI bus takes **31 ms**. The first is why the
profile keeps no framebuffer; the second is why damage matters more on
this device than on a desktop (T13.8).

## M27/T27.1 — what the border cost, measured 2026-09-18

The border is a `Style` property (`docs/plan-widget-parity.md` T27.1
settles why). Twelve of M27's thirty-three widgets are bordered controls
and the framework could not draw one: no field, and no command.

**Measured before and after on the same day and toolchain**, by stashing
the change rather than trusting the figure this document already carried:

| | `.text` | `.rodata` | total |
|---|---:|---:|---:|
| before (`5c7f6db`) | 26,396 | 12,784 | 39,397 |
| **after T27.1** | **27,072** | **12,804** | **40,093** |
| Δ | **+676** | **+20** | **+696** |

### M27/T27.11 — `Fields` widened to a `u32`, measured 2026-09-19

Zero. `.text` 27,072, `.rodata` 12,804, total 40,093 — byte-identical
before and after, `git stash` on either side of the same link.

`Fields` grew from `u16` to `u32` to hold a seventeenth bit
(`Fields::BORDER`; the first sixteen were taken). It is a field of
[`Seed`](../crates/fulgurite/src/style.rs), which also holds a
`&'static str` and a `fn` pointer, so the extra two bytes fall inside
padding the struct already had. `Event::Hover` cost nothing either:
`Event` is still 16 bytes, asserted by `tests/gesture.rs`.

Recorded because "it was free" is a measurement, and the alternative is
the next reader re-deriving it — or assuming it was not.

`.text` is now **41.3% of the 64 KB ceiling**, from 40.3%. `.bss` is
unchanged at one exempted 4-byte symbol.

**The baseline in the table above had drifted again, and by more than
last time.** That table's last row is 22,606 for M18+M19 and the prose
below it says 22,458; the actual linked `.text` at `5c7f6db` is
**26,396** — a **16.8%** understatement, accumulated across M22, M24,
M25 and M26, none of which re-measured. This is the third time this
document has been caught with a stale baseline, and the pattern is the
same each time: `scripts/check_text.sh` gates the *ceiling*, so drift
below it is invisible. The ceiling is the gate; a per-milestone row is a
habit, and the habit lapsed.

### RAM, which is the real cost

| | before | after | Δ |
|---|---:|---:|---:|
| `Style` | 72 B | **80 B** | +8 |
| `NodeState` | 76 B | **84 B** | +8 |
| **per node** | 148 B | **164 B** | **+16 (+10.8%)** |
| 100 nodes | 14.5 KB | **16.0 KB** | +1.5 KB |

**Eight bytes twice, and neither was avoidable at this design.** Both
structs' tails were *exactly* full: `Style`'s `align`/`focus_ring`/
`cursor`/`visible` and `NodeState`'s three `bool`s plus `focus_ring`
each fill one 4-byte slot with nothing spare, so `border_width: u8` cost
four bytes in each and `border_color: Color` four more. The `u8` is kept
for its semantics — a border wider than 255 px is not a border — not for
a size it does not buy.

`NodeState` grew because `Node::paint` has no `&[Style]` and must not
re-cascade: the border travels to paint the way `bg` and `radius` do.

**Two ways to get half of it back, both declined here and both
measurable:**

- **Pack `NodeState`'s three `bool`s into a flags byte.** That frees
  three bytes, `border_width` fits, and `NodeState` stays 80 rather than
  84. It changes `st[i].pressed` at every read site.
- **Move `align` out of `Style`.** Only containers read it — every
  reader is in the derive's container layout. But `i18n::mirror_styles`
  rewrites it in one flat pass over the style array, and per-widget
  alignment makes RTL mirroring a tree walk through a trait method every
  custom container must remember to implement.

Both are packing exercises with real API cost, and pairing either with a
widget milestone would hide one behind the other. They are named here so
the next reader of this budget knows the 164 is a choice.


## M28 and the embedded profile (2026-09-20)

**Zero deferred-work symbols link into a leaf profile**, and that is the
measurement M28/T28.7 owes rather than a `.text` delta.

`.text` is deliberately *not* the measure. `fulgurite::inbox` and
`fulgurite::spawn` are behind the `std` feature and `fixtures/embedded`
does not enable it, so that number cannot move whatever M28 does — a
bound computed from the wrong quantity, which is the shape `AGENT.md`
records twice. The falsifiable form of the same claim is a symbol count,
and zero is a bound an addition can actually cross.

`scripts/check_text.sh` now prints it beside the Toggle count:

```
text: .text 27036 B of 65536 (41.3% of budget), 3 Toggle symbols linked, 0 task symbols (bound 0)
```

**The gate is shown able to fire**, because a gate that refuses
everything and a gate that refuses nothing look identical at zero. With
the pattern pointed at a module that *is* linked
(`fulgurite::ops::`), it reports `11 deferred-work symbols linked …
expected 0`, prints the offenders and exits non-zero. That injection
proves the counting, comparison and reporting work; the emptiness of the
real pattern is the property being asserted, and the two claims are
separate.

*(Amended 2026-11-18, M92/T92.31: the three tables are in
`fulgurite::deferred` and build without `std`, so the count is by type,
and it is 0 only for a firmware whose application declares no timer.
"A timer, below std" above has the gate as it stands.)*

### `Ui` re-budgeted 1,152 → 1,168 B on the target

Not M28's cost. **M26/T26.17 finding 12**: `MeasureKey` gained the
display scale, because the measurer's answer depends on it and the memo
did not key on it — so an ordinary monitor-to-monitor drag served a box
measured for the other display (`docs/results-frame-and-types.md`).

Four bytes on each of the four memo-holding widgets in the eleven-node
fixture. **Attributed rather than assumed**: removing the field returns
the number to exactly 1,152.

It is paid because the alternative is a text box that is wrong on one of
two monitors. The `const` assert in `fixtures/embedded/src/lib.rs` moves
with the argument, which is what a re-budget means here.

**Found late, and that is worth recording.** The assert is a `const` on
the `thumbv7em-none-eabihf` target, which only `just check-extra` and
`just firmware-size` build. The per-commit path — `just static`,
`cargo test --workspace`, `cargo clippy` — never targets it, so the
regression survived four green commits. `just static` is pure bash by
design and compiles nothing; the cross build is where this class of
gate lives, and it has to be run deliberately.

### `Ui` re-budgeted 1,168 → 1,176 B on the target — M45/T45.2

`MeasureKey` gained the measurer's generation (`TextMeasure::generation`),
so a box measured by one font stack is not served to a frame measured by
another — the key half of R2-F1 (`docs/plan-text-correctness.md` §2.3).
**Attributed**: with the field removed and everything else in T45.2 kept
(the limits as bit patterns, `TextInput`'s key built on `MeasureKey` with
a `u32` length), the number is exactly 1,168. A `u64` length, which the
old tuple had, made it 1,192; the length is a `u32` because no field
holds 4 GB. `.text` after it: 27,964 B, inside the headline's 1%.

### `Ui` re-budgeted 1,176 → 1,192 B on the target — the M56 merge

**Attributed by type**, each measured on `thumbv7em-none-eabihf` in both
trees: `Label` 56, `Button` 72, the three toggles 12 each, `Fixed` 8 and
the derived `Controls` 144 are unchanged; `TextInput<InlineText<64>>`
went 932 → 948 B. The sixteen bytes are M57's fields on it —
`read_only` and `submitted` (`bool`), `presses` (`u32`, the press edge
the combobox reopens on) and `placeholder_w` (`f32`). The branch asserted
1,168 throughout M57 and the assertion never ran: `fixtures/embedded` did
not build for the target on the branch (`alloc` and `f32::ceil` in
`no_std` code), which the merge fixed. So the cost was paid in M57 and
first measured here.

### `Ui` re-budgeted 1,192 → 1,216 B on the target — M80/T80.2

`MeasureKey` gained `flow`, the node's `Style::line_height`, so a restyle
that changes only the pitch is not served the box measured at the old one
(`crates/fulgurite/tests/measure_key.rs`). Four bytes of key, 32 → 36,
on each of the four memo-holding widgets in the eleven-node fixture,
which alignment makes **24**: the title `Label`'s `Measured` +4, the field
`TextInput`'s shaped key +4, and each of the two `Button`s' `FoldedText`
+8, because its `u64` fold rounds the tuple up to a multiple of eight.
**Attributed** by removing the field and everything else in T80.2 kept:
1,192 exactly. `Style` stays **80 B** and `NodeState` **84 B** (T80.2 took
one spare tail byte of each, `line_height`), so `PER_NODE_RAM` is still
164 B, **16.0 KB per 100 nodes** (`tests/cursor.rs` prints it). T80.3's
`Label.fit` was to be the next `Ui` move; it is not on the target (below).

### `Ui` stays 1,216 B on the target — M80/T80.3

T80.3 gave `Label` its cut, `fit: (u32, f32)`, **+8 B per `Label`** where
there is an allocator (`Label<&str>` 72 → 80 B and `Label<String>` 80 → 88
on the host; `AppBar` 72 → 104, the memo moved onto a `FoldedText` keyed by
`MeasureKey`). With the field on the leaf tier the fixture's `Ui` measured
**1,224 B** on `thumbv7em-none-eabihf` (one title `Label`, +8). K80b's
fallback (next section) takes the cut out of the leaf tier, and the field
with it, so the asserted figure is unchanged at **1,216 B**; the
`alloc-tier` record build keeps the cut and asserts **1,224 B**. `Style` stays
**80 B**, using its last spare tail byte for `overflow`, and `NodeState`
**84 B**, untouched (the cut is made in layout and paint needs no copy):
`PER_NODE_RAM` is 164 B, **16.0 KB per 100 nodes** (K80a holds;
`tests/cursor.rs` prints it).

### `Ui` re-budgeted 1,216 → 1,224 B on the target — M92/T92.96 (2026-11-20)

`TextInput` gained `kind: &'static str` (R-g-close-49, `c52d8e95`): the
kind its instance answers, so a composite that renames its field's seed
(a `SearchField`'s `searchinput`) answers that kind from the node too.
On the target a `&'static str` is two words, and the tree has one field:
`Ui` is 1,224 B, and 1,232 B on the `alloc-tier` record build. The commit
asserted neither, and the fixture's `const` assertion stopped the thumb
build at the branch tip; M92/T92.44 measured and re-budgeted it.
`just firmware-delta 549a85b5` (that commit's parent), on `size`: `.text`
+48, +12, +16, +16, +12 and +86 B on `firmware`, `firmware_interactive`,
`firmware_bind`, `firmware_cascade`, `firmware_timer` and
`firmware_partial`, inside K4's 550 B.

**Undone the same day** (`701e84f7`): the kind is a zero-sized type
parameter (`InputKind`), the field is gone, and `Ui` is 1,216 B again
(1,224 B on the `alloc-tier` build), asserted by the fixture.

### `Ui` re-budgeted 1,216 → 1,184 B on the target — M92/T92.60 (2026-11-21)

`MeasureKey` holds a wrap width and a maximum height in place of the four
limits (R-g-frame-1, `docs/results-frame-cost.md`, "A size change in a
column"): 36 → 28 B. The fixture's four memo-holding widgets each carry
one key, so `Ui` is **1,184 B** on `thumbv7em-none-eabihf` and **1,192 B**
on the `alloc-tier` record build, both asserted. A saving, not a cost:
32 B of RAM, and `PER_NODE_RAM` does not move (it is state and style).

### M92 Phase F's firmware cost (T92.60 to T92.63, 2026-11-21)

`scripts/firmware_delta.sh <commit> print` from the group's tip against
each task's commits, on `size`; each task's figure is the difference of
two. `.text` on `firmware_interactive` (K4's bound, 550 B), and on the
binary that moved most:

| task | `firmware_interactive` | the most moved |
|---|---|---|
| T92.60, the memo's key (`2c7c8b02`) | +20 | `firmware_partial` +78 |
| T92.61, sorted marks (`a20d3c10`) | +240 | **`firmware_bind` +1,904** |
| T92.62 (a), hover (`404c4046`) | 0 | 0 |
| T92.62 (b), `Consumed::ran` (`998fe3d3`) | +20 | 0 elsewhere |
| T92.63, the cascade (`551b6da5`) | −36 | 0 elsewhere |
| T92.63, `List` (`7414bf3a`) | 0 | 0 (no list on the firmware) |

`.rodata` did not move. Every task is inside K4. **`firmware_bind`'s
+1,904 B is unexplained**: the binary takes the same `Boundaries` the
interactive one does, and neither moving `mark` out of line nor the
search into one out-of-line body moved it (both +1,916 and +1,928). It
is not gated, and it is recorded rather than chased
(`docs/results-review-d06e7bec.md` §7, R-g-close-65). `just stack` at the
tip: a cold frame 1,288 B, unchanged.

**Explained 2026-11-21 (M92/T92.100, R-g-close-65).** Both sides rebuilt
on `size` with symbols kept (`--config profile.size.strip=false`), at
`a20d3c10` and its parent `4a3cbb4a`: `firmware_bind` reads 19,830 and
21,734 B, the same +1,904. By `nm --size-sort`, **1,560 B of it is
`compiler_builtins::mem::memmove`**, linked for the first time: the
sorted insert shifts its tail with `copy_within`
(`crates/fulgurite/src/invalidate.rs`, `Boundaries::mark`), and nothing
else this binary links moved memory. `_start` (everything inlined into
the frame) grew 252 B, `Changed::is_clean` 70 B, and 22 B is the
`__aeabi_memmove4` shim and an index check. `firmware_interactive`
already linked the same `memmove` at the parent, which is why it moved
only +240 B. So the figure is a library routine's one-time cost, paid
once by any firmware that moves memory at all, and not a cost per mark;
it closes as `measured`, with no change.

### M92 group 8's firmware cost (T92.69 to T92.72, 2026-11-21)

`scripts/firmware_delta.sh <commit> print` from the group's tip against
each task's commits, on `size`; each task's figure is the difference of
two. `.text` (`.rodata` did not move on any binary):

| task | `firmware_interactive` | the others |
|---|---|---|
| T92.69, text memos (`e15c4ab0`) | 0 | 0 |
| T92.70, the line index and the scratch (`38cc317d`) | +4 | +4 each (a saturating add) |
| T92.71, the glyph cache and decoding (`e238e66f`) | 0 | 0 (nothing of it is linked) |
| T92.72, widget odds (`29f56839`) | −110 | `firmware` −348, `firmware_bind` −382, `firmware_cascade` −498, `firmware_timer` −384, `firmware_partial` −104: the tick's two lines |
| T92.72, the rebind and `on_change` (`02f115bd`) | 0 | 0 |
| T92.72, R-g-close-42 and -69 | 0 | 0 |

Every task is inside K4. **R-g-widgets-13's kill did not fire**: the
fixture's painter records a line as a command, and no firmware links the
device's line rasteriser; a device that turns on `fulgurite-device`'s
`line` pays for it there. The leaf `Ui` stays 1,184 B; the alloc-tier
record's is **1,448 B** (1,192 before), a 16 B cluster on that tier
(`fixtures/embedded/src/lib.rs`). `just stack` at the tip: a cold frame
1,288 B, unchanged.

### A masked `TextInput`'s RAM — M104/T104.8 (#12, 2026-12-21)

The mask (`TextInput::set_masked`, `set_mask_part`) exists only where
there is an allocator, so the leaf `Ui` stays 1,184 B and every firmware
reads +0 (`just firmware-delta 0159248f`). The alloc-tier record's `Ui`,
which holds one `TextInput`, measured **1,480 B** with the mask's fields
inline (a flag, the part function, the shown string, its range and
count: 32 B) and **1,456 B** with them behind one boxed pointer that is
`None` until a field is first masked (+8 B: the pointer and its
padding). The boxed form ships; the record is 1,456 B (1,448 before;
`fixtures/embedded/src/lib.rs`).

### K80b's fallback: the leaf tier reads `TextOverflow` as `Wrap` — M80/T80.3

`just firmware-delta 3b99585 print` on the first build, with the cut in
every tier: `firmware` **+5,622 B** `.text` and **+3,078 B** `.rodata`. Most
of that was not the cut: `&text[..end]` indexing linked `str`'s slice-error
path (`slice_error_fail_rt` 1,096 B, `char::escape_debug_ext` 490,
`unicode::printable::is_printable` 720, the `grapheme_extend` offsets table 767,
`Formatter::pad` 470) for a panic the code cannot reach, since every
offset is a boundary by construction. With every slice a `get` the cut
still cost **+2,024 B** on `firmware` and +1,844 B on
`firmware_interactive` (`fit::cut` 744 B, `measure_label` 388,
`Label::layout`/`paint` growth), which would have put M80a at 2,710 of
K80b's 1,024 B. So the plan's own fallback applies: without `alloc`,
`Label` measures every mode as `Wrap`, its `fit` field is compiled out, and
its seed does not declare `Fields::OVERFLOW` (so the sheet lint reports an
`overflow` rule there as the no-op it is). `AppBar` keeps cutting in every
tier through `fit::cut`, by `char` where there is no allocator, and is not
in any firmware.

### RAM: `Style` 80 → 84 B, `NodeState` stays 84 — M82/T82.3

| | before | after | Δ |
|---|---:|---:|---:|
| `Style` | 80 B (80 used) | **84 B** (81 used) | +4 |
| `NodeState` | 84 B (83 used) | **84 B** (84 used) | 0 |
| **per node** (`PER_NODE_RAM`) | 164 B | **168 B** | **+4 (+2.4%)** |
| 100 nodes | 16.0 KB | **16.4 KB** | +0.4 KB, against 24 KB |
| `Ui`, the fixture's widget structs, on the target | 1,216 B | **1,216 B** | 0 |

`Style.background_fill: u8`, the fill table index
(`docs/plan-paint-vocabulary.md`), needs one byte in `Style` and its paint
copy one in `NodeState`. M80 had taken both of `Style`'s spare tail bytes
(`line_height`, `overflow`), so the byte cost a 4-byte slot; it took
`NodeState`'s last spare byte, which did not grow. That is the
re-budget `docs/plan-iced-roadmap.md` §2.1 assigned this task, and the
figures are the plan's (81/84 and 84/84). `tests/cursor.rs` asserts both
sizes and, beside them, the **used** bytes (the field sizes summed, with
every field destructured by name), because a second `u8` beside this one
would still pad to 84 and `size_of` alone would not see it; the
injection reads 82 against 81. `fixtures/embedded/src/lib.rs` asserts
`STYLE == 84` and `PER_NODE_RAM == 168` on the target; `Ui` holds no
`Style`, and its assertion (1,216) held on the thumb build unchanged.

### RAM: `Style` stays 84 B, `NodeState` 84 → 88 — M86/T86.1

| | before | after | Δ |
|---|---:|---:|---:|
| `Style` | 84 B (81 used) | **84 B** (82 used) | 0 |
| `NodeState` | 84 B (84 used) | **88 B** (88 used) | +4 |
| **per node** (`PER_NODE_RAM`) | 168 B | **172 B** | **+4 (+2.4%)** |
| 100 nodes | 16.4 KB | **16.8 KB** | +0.4 KB, against 24 KB |
| `Ui`, the fixture's widget structs, on the target | 1,216 B | **1,216 B** | 0 |

`Style.transition: u8` (tens of ms, `docs/plan-transitions.md`) took
`Style`'s byte 82 and did not grow it. Its level,
`NodeState.pointer_mix`, found `NodeState` full (M82 took the last byte)
and grew it by four: K1's end-of-plan maximum, 172 B per node
(`docs/plan-iced-roadmap.md` §2.1; `docs/results-transitions.md` K86d).
**A `u32`, not the plan's `u16`**: both make the struct 88 B, but a `u16`
left two bytes of padding, and the fixture's `[NodeState::default(); N]`
then compiled to a clear per element and a store per field — `_start`
**+142 B**, K86a fired at +140 / +164 / +148 / +144. With no padding the
array clears in one call again. `tests/cursor.rs` asserts 84 / 88 and the
used bytes 82 / 88; `fixtures/embedded/src/lib.rs` asserts `NODE_STATE ==
88`, `STYLE == 84` and `PER_NODE_RAM == 172` on the target, and `Ui`'s
1,216 held. The firmware never writes the level: the blend that reads it
is behind the core `transitions` feature, which only the shell enables.

### RAM: `Style` 84 → 96 B, `NodeState` stays 88 — M63/T63.1

| | before | after | Δ |
|---|---:|---:|---:|
| `Style` | 84 B (82 used) | **96 B** (94 used) | +12 |
| `NodeState` | 88 B (88 used) | **88 B** (88 used) | 0 |
| **per node** (`PER_NODE_RAM`) | 172 B | **184 B** | **+12 (+7.0%)** |
| 100 nodes | 16.8 KB | **18.0 KB** | +1.2 KB, against 24 KB |
| the partial firmware's tree, `Streaming<18>` and line buffer (`cargo run -p embedded --bin embedded`'s `partial: RAM` line) | 9,432 B (3,360 + 952 + 5,120) | **9,640 B** (3,552 + 968 + 5,120) | +208, against 24,576 |

`Style.limits` (`docs/plan-style-capabilities.md` T63.1): four size
limits as whole-px `u16`s, an aspect ratio as two bytes and a one-byte
mask of which are present, 12 B with its pad. The first build (`69936c2d`,
reverted) had no mask and was 92 B; the mask makes the per-node check one
byte compare, and the 93rd byte padded to 96. K63.1 allows `Style` 108 B
over M63. The layout code that honours the limits is behind the core's
`rich-style` feature, which `std` implies and no firmware enables,
because with it linked `firmware_interactive` grew 1,950 B against K4's
550. **Without it, on `size`, against `a8228374`**: `firmware` +100 B,
`firmware_interactive` +212 B (bound 550), `firmware_bind` +40,
`firmware_cascade` +168 (its delta over the paint-only firmware 2,274 B,
bound 2,304), `firmware_timer` +20, `firmware_partial` −124; `.rodata`
+48 B on `firmware_interactive` and `firmware_cascade`, the two with a
sheet (`Patch` 128 → 144 B on the host), and +0 on the rest. The firmware
keeps the derive's per-node copy of `Style`, which a host now borrows
(`ops::BORROW_OWN_STYLE`): borrowed, `firmware_cascade` grew 538 B under
fat LTO. `just stack`: cold frame 1,288 → 1,312 B, warm 1,120 → 1,144,
chain sheet 608 → 624, timer session 1,440 → 1,472, the rest unchanged
(bound 4,096 each). `tests/cursor.rs` asserts 96 / 88 and the used bytes;
`fixtures/embedded` asserts `STYLE == 96` and `PER_NODE_RAM == 184` on
the target.

### RAM: `Style` 96 → 100 B, `NodeState` stays 88 — M63/T63.2

| | before | after | Δ |
|---|---:|---:|---:|
| `Style` | 96 B (94 used) | **100 B** (98 used) | +4 |
| `NodeState` | 88 B (88 used) | **88 B** (88 used) | 0 |
| **per node** (`PER_NODE_RAM`) | 184 B | **188 B** | **+4 (+2.2%)** |
| 100 nodes | 18.0 KB | **18.4 KB** | +0.4 KB, against 24 KB |
| the partial firmware's tree, `Streaming<18>` and line buffer (`cargo run -p embedded --bin embedded`'s `partial: RAM` line) | 9,640 B (3,552 + 968 + 5,120) | **9,688 B** (3,600 + 968 + 5,120) | +48, against 24,576 |

`Style.margin` (`docs/plan-style-capabilities.md` T63.2): four whole-px
sides packed in a `u32`, so the per-child check is one four-byte compare
and needs no mask byte. The layout code that honours a margin is behind
the core's opt-in `margin` feature, which no firmware enables (nor `std`,
because K63.2 fired with it on by default), so the firmware stores a
margin and applies none. **On `size`, against `c6fa9caa`**: `firmware` +2 B,
`firmware_interactive` −30 B (bound 550), `firmware_bind` −20,
`firmware_cascade` +8 (its delta over the paint-only firmware 2,280 B,
bound 2,304), `firmware_timer` −16, `firmware_partial` −76; `.rodata`
+48 B on `firmware_interactive` and `firmware_cascade`, the two with a
sheet (`Patch` 144 → 160 B on the host: an `Edges` and a side mask), and
+0 on the rest. `just stack`: cold frame 1,312 → 1,320 B, warm 1,144 →
1,152, the rest unchanged (bound 4,096 each). A shape that named the
offer before the derive's margin branch cost `firmware` 518 B and the
cold frame 336 B with every margin path folded away; the plan has it.
`tests/cursor.rs` asserts 100 / 88 and the used bytes;
`fixtures/embedded` asserts `STYLE == 100` and `PER_NODE_RAM == 188` on
the target.

### RAM: `Style` 100 → 104 B, `NodeState` 88 → 96 B — M63/T63.6

| | before | after | Δ |
|---|---:|---:|---:|
| `Style` | 100 B (98 used) | **104 B** (104 used) | +4 |
| `NodeState` | 88 B (88 used) | **96 B** (94 used) | +8 |
| **per node** (`PER_NODE_RAM`) | 188 B | **200 B** | **+12 (+6.4%)** |
| 100 nodes | 18.4 KB | **19.5 KB** | +1.1 KB, against 24 KB |
| the partial firmware's tree, `Streaming<18>` and line buffer (`cargo run -p embedded --bin embedded`'s `partial: RAM` line) | 9,688 B (3,600 + 968 + 5,120) | **9,832 B** (3,744 + 968 + 5,120) | +144, against 24,576 |

`Style.shadow_color` and `Style.shadow_offset`
(`docs/plan-style-capabilities.md` T63.6): a colour and two signed bytes,
copied to `NodeState` for paint, where they took the last of its tail
padding and the four bytes after it. Honoured behind `rich-style`, as size
limits are, so the firmware stores a shadow's look and paints the drop in
30% black. **On `size`, against `87ac905c`**: `firmware` +30 B,
`firmware_interactive` +122 B (bound 550), `firmware_bind` +334,
`firmware_cascade` +12 (its delta over the paint-only firmware 2,262 B,
bound 2,304), `firmware_timer` +182, `firmware_partial` +264; `.rodata`
+24 B on `firmware_interactive` and `firmware_cascade`, the two with a
sheet (`Patch` 160 → 168 B on the host: a colour, an offset and a mask
byte), and +0 on the rest; the paint-only headline 0.78% off (tolerance
1%). **A control built from `87ac905c` with the same bytes on the three
structs and no code** reads +32, +88, +276, −82, +120 and +72, so most of
the bind, timer and interactive growth is the structs' size, and the code
costs −2, +34, +58, +94, +62 and +192 B (the partial firmware links the
device band's and retention's shadow, which now take the colour and the
offset). `just stack`: cold frame 1,320 → 1,328 B, warm 1,152 → 1,160,
chain sheet 624 → 632, timer session 1,472 → 1,488, band walk 1,256 →
1,264, partial update 2,200 / 2,312 → 2,208 / 2,328 (bound 4,096 each).
`tests/cursor.rs` asserts 104 / 96 and the used bytes; `fixtures/embedded`
asserts `STYLE == 104`, `NODE_STATE == 96` and `PER_NODE_RAM == 200` on
the target.

### RAM: `Style` stays 104 B on the target, 108 on a host — M63/T63.3

| | before | after, target | after, host (`rich-style`) |
|---|---:|---:|---:|
| `Style` | 104 B (104 used) | **104 B** (104 used) | **108 B** (105 used) |
| `NodeState` | 96 B (94 used) | **96 B** (95 used) | **96 B** (95 used) |
| **per node** (`PER_NODE_RAM`) | 200 B | **200 B** | 204 B |
| 100 nodes | 19.5 KB | **19.5 KB** | 19.9 KB, against 24 KB |

`text-align` (`docs/plan-style-capabilities.md` T63.3) is stored beside the
overflow in `Style::text_flow` **only where the build honours it**
(`ops::HONOURS_TEXT_ALIGN`, the core's `rich-style`), which K63.1's
fallback names: every shape of the byte the firmware could see cost it its
K63.2 margin. On `size`, against `b885722e`, with the alignment a field of
its own in every build (`Style` 108 B): `firmware` **+198 B** (the headline
1.94% off, tolerance 1%), `firmware_interactive` +90, `firmware_bind` +110,
`firmware_cascade` +210 (its delta 2,274 B), `firmware_timer` +312,
`firmware_partial` +394 — and a control with the same four bytes on
`Style` and no code read +62, +38, +54, +30, +64 and +42. Packed into the
overflow's byte (`Style` 104 B), rustc ordered the one-byte fields
differently (it sorts them by the values they leave unused) and the
derive-emitted `type_defaults` grew: `firmware` +134 to +144. **As shipped**
(no alignment stored on the target, the paint-only firmware's `Style` the
one it had): `firmware` **+16 B** (headline 0.87% off, tolerance 1%),
`firmware_interactive` **−72 B** (K4, bound 550), `firmware_bind` +24,
`firmware_cascade` +12 (its delta over the paint-only firmware 2,258 B,
bound 2,304, so `scripts/check_text.sh`'s bound did not move),
`firmware_timer` +20, `firmware_partial` +70; `.rodata` +0 on all six
(`Patch`'s `Option<TextAlign>` landed in its tail padding: 168 B on the
host). The growth is the extra argument of `Painter::text_spaced` and
`TextPaint::place` (the fixture's `Checksum` folds the byte beside the line
height; a fold of its own only where it was not `Start` cost 32 B more).
`just stack`: cold frame 1,328 B, warm 1,160, chain sheet 632, timer
session 1,488 (unchanged), band walk 1,264 → 1,288, partial update 2,208 /
2,328 → 2,240 / 2,360 (bound 4,096 each). `scripts/check_bss.sh` green.
`tests/cursor.rs` asserts 108 / 96 and the used bytes on the host;
`fixtures/embedded` asserts `STYLE == 104`, `NODE_STATE == 96` and
`PER_NODE_RAM == 200` on the target (108 / 204 in a host build of the
fixture, whose `fulgurite` has `rich-style` by feature unification).

### `Selectable` costs the firmware nothing — M80/T80.4

`just firmware-delta 1cd123e firmware=0 firmware_interactive=0
firmware_bind=0 firmware_cascade=0`: **+0 B** `.text` and `.rodata` on all
four binaries, so the headline and the four-binary table above stand as
T80.3 measured them (until T80.5 moved them, below). `Selectable` is behind `alloc`, which the leaf tier
does not take, and `Label`'s paint split (`paint_ground`, `paint_run`,
`pub(crate)` and `#[inline]`) compiles to the same code. The gate's
injection, `paint_run` marked `#[inline(never)]`, prints +28 / +332 / +40 /
+28 B `.text` and fails all four by name. `Label` stays 80 B on the host
and the embedded `Ui` 1,216 B; `Style` and `NodeState` are untouched.

### The `caret_rect` slot — M80/T80.5

`just firmware-delta cf1f623` (K4's default: 1,000 B on
`firmware_interactive`, the others printed):

| binary | `.text` | `.rodata` |
|---|---|---|
| `firmware` | 29,526 → 29,586 (**+60**) | +16 |
| `firmware_interactive` | 63,072 → 63,188 (**+116**, bound 1,000) | +44 |
| `firmware_bind` | 32,990 → 33,046 (**+56**) | +16 |
| `firmware_cascade` | 31,666 → 31,726 (**+60**) | +16 |

One slot on every `Node` vtable and the shared `None` default body, on
every binary; on the interactive one also `TextInput`'s override and its
clip and scroll fix (`docs/results-text.md` M80/T80.5). Not D6 growth (D6
names `text_spaced` and `fills`); reported to the owner with the number.
`Style`, `NodeState` and the embedded `Ui` are untouched.

### `GlyphKey` costs the firmware nothing — M81/T81.1

`just firmware-delta faeffe7 firmware=0 firmware_interactive=0
firmware_bind=0 firmware_cascade=0` (K4's comparator, Δ 0 on all four as
`docs/plan-shaped-paint.md` bounds it): **+0 B** `.text` and `.rodata`
on every binary. The core gained `text::GlyphKey`, a plain 8 B struct no
firmware names, and the shell, which the firmware does not link, wraps
it in `GlyphId`.

### `Cluster::rtl` — M81/T81.2

`just firmware-delta cdaf0ec firmware=64 firmware_interactive=64
firmware_bind=64 firmware_cascade=64` (K4's comparator at the plan's
tighter 64 B per binary): **−220 / −240 / −220 / −220 B** `.text`,
`.rodata` +0 on all four. `size_of::<Cluster>()` stays **12 B**
(`crates/fulgurite-text/tests/shaper.rs` prints it): `rtl` takes a
byte of `line`'s padding.

**What the field costs, from a symbol diff of the two builds**:
`BakedFace::shape` **+8 B** (the `rtl: false` stores in its cluster
constructors), the one growth on every binary. The rest is codegen the
field moved: `TextInput::paint` −42, `place` −8, `caret_rect` −8 and
`on_event` −16 on the interactive binary, and `Panel::new` /
`Device::new` **−176**, the fixture's zeroing of the default tree.

**The first build was over the bound**: +150 / +134 / +154 / +154 B. With
the literal `Cluster { .., rtl: false }` repeated in
`InlineClusters::default`, `TextInput::default` came out of line at
**602 B** where `Panel::new` had cleared the buffer with
`__aeabi_memclr8`. Written through a `const` element the default is a
clear again, and `Panel::new` comes out 176 B smaller than at the parent
— so this task's net is negative, and part of it is a saving the parent
could have had.

**That saving hides the plan's injection from the parent comparison**,
which is a finding about the gate, not a pass: `BakedFace` computing
`rtl` through an `#[inline(never)]` range-check chain over the Hebrew and
Arabic blocks, called per cluster, prints −36 / −48 / −32 / −28 B against
`cdaf0ec` and passes. Against a snapshot of this task's tree (a dangling
commit of the work tree, so the base is T81.2 without the injection) the
same injection prints **+184 / +192 / +188 / +192 B** and fails all four
by name; restored, the snapshot comparison prints +0 on all four.

### `TextInput`'s caret and tint over bidi runs — M81/T81.5

`just firmware-delta 3f5c7e3` (K4's default, `firmware_interactive=1000`):
**+860 / +844 / +860 / +860 B** `.text`, `.rodata` **+40** on all four
(the new module's panic locations). Every binary links `TextInput`, so
every binary pays: from a symbol diff of the two builds, `caret::spans`
**+708**, `caret::at` **+242**, `TextInput::spans`' closure and its
`&mut dyn FnMut` shim **+144 + 144**, against `TextInput::paint` **−310**
(its two inline selection and composing rects), `place` −72, and on the
interactive binary `caret_rect` −72 and `on_event` +60. `Style`,
`NodeState` and the embedded `Ui` are untouched.

**The first build was over K4's bound**: +1,464 B on
`firmware_interactive` (+1,472 on the others), with `caret::spans`
generic over its closures, so `TextInput`'s selection and its composing
underline each had a copy. Taking the callback as `&mut dyn FnMut` and
the line ends as a slice leaves one copy for all three widgets.

### The end wins a click's tie — M81/T81.6

`just firmware-delta 46072b7` (K4's default): **+0 / −708 / +0 / +0 B**
`.text`, `.rodata` +0. Only `firmware_interactive` dispatches a press, so
only it links `TextInput::offset_at`, which inlines into
`TextInput::on_event`: a symbol diff of the two builds puts all −708 B in
`on_event`, and no other symbol moves. A shrink for an added comparison
is an inlining decision, not a saving the change earns; recorded as
measured. The paint-only headline above is unchanged.

### Subpixel pens cost the firmware nothing — M81/T81.8

`just firmware-delta 3b3760d` (K4's default): **+0 B** `.text` and
`.rodata` on all four binaries. The phase is decided and rasterised in
the shell (`text::pen_of`, `FontStack::rasterize`), which no firmware
links; the core changed only `GlyphKey::phase`'s rustdoc.

### The headline re-measured at the M56 merge — 2026-09-29

`scripts/check_text.sh` refused the merge: **28,616 B** linked against the
27,964 B headline, 2.33% over its 1% tolerance. `main` at `1a59224` links
**28,020 B** on the same toolchain, so the merge adds **596 B**, and the
branch's M56/M57 work is all of it — like `Ui` above, the branch's
fixture never linked for the target. Netted by owner from a symbol diff
of the two binaries (inlining moves code between symbols, so single
symbols overstate): `Toggle` layout and paint +508, `SeedRoles::apply`
+314 (M57/A8's palette roles), `TextInput::paint` +298 (the centred,
clipped line), `ops::shaded` +240, `ops::record_painted` +124 (M56's
`paints` flag); `Button` and the derived `Ui` net about zero or below.

The other three binaries, same build: `firmware_interactive` **61,922 B,
75.6% of 80 KB** (94.5% of the 64 KB ceiling then; 56,802 in the
M55/T55.5 table below — the dispatch path carries M57's input work: the
press latch, focus moves, the combobox's edges), `firmware_bind` 32,008,
`firmware_cascade` 30,644 (delta over paint-only 2,028, bound 3,072).
Every binary is gated on the ceiling, and the interactive one had
**3,614 B** left under 64 KB, which is why the owner raised it to 80 KB
(D5): **19,998 B** left at the merge. The table below is the current four-binary
record.

### All four, against 80 KB — M80/T80.2 (2026-10-04)

`scripts/check_text.sh` and `scripts/firmware_delta.sh`, release,
`thumbv7em-none-eabihf`. **This table is the one K4
(`docs/plan-iced-roadmap.md`) rewrites** when a task moves a binary; the
dated tables above and below were measured against the 64 KB ceiling
that held then, and stay as measured. First written by M80/T80.0 at
`553fa5e` (the M56/M61 merge; the "at `553fa5e`" column), rewritten by
T80.1 (`Painter::text_spaced` required, `text_weighted` provided, the
`Cmd::Text.line_height` byte folded by `Checksum`), T80.2
(`Style.line_height` measured by `Label` and painted through
`text_spaced`), T80.3 (`Style.overflow`, with the leaf tier reading it
as `Wrap`, and `Label` measuring against its own width less its padding)
and T80.5 (the `Node::caret_rect` slot; T80.4 moved nothing),
re-measured by M81/T81.1 (the core's `GlyphKey`, which no firmware
names: Δ 0 on all four), rewritten by M81/T81.2 (`Cluster::rtl`, and
`InlineClusters::default` through a `const` element; the section below),
re-measured by M81/T81.3 (`Label` placing a right-to-left cut's `…`
at the left, behind `alloc`, which the leaf tier drops: Δ 0 on all four,
`just firmware-delta 4ccde3b`), and rewritten by M81/T81.5 (`TextInput`'s
caret and selection through the `caret` module; the section below);
rewritten by M81/T81.8 to carry M81/T81.6's −708 B on
`firmware_interactive` (its own section above), which T81.6 had recorded
there and not here, and re-measured by T81.8 itself: Δ 0 on all four
(`just firmware-delta 3b3760d`). Re-measured by M82/T82.0 (pins and a
results doc, no firmware source): Δ 0 on all four (`just firmware-delta
b873ab0`), `firmware_interactive` at 18,836 B of headroom
(`docs/results-paint-vocabulary.md` T82.0). Rewritten by M82/T82.1
(`Stops` offsets in 1/255 steps): **+16 B** on all four, `.rodata` +0,
all of it in `Stops::sample` by a symbol diff (the byte-to-fraction
conversion; the firmware reaches `sample` only through
`Painter::gradient`'s provided flat fill), printed by `just
firmware-delta 8301746 print`. Rewritten by M82/T82.2 (radial and
rounded gradients): **+136 B** on `firmware` and **+16 B** on the other
three, `.rodata` +0, all of it in `Painter::gradient` by a symbol diff
(its provided default now draws a `rounded_rect` with the gradient's
corner instead of a `rect`, and takes the shape and corner it ignores;
on the paint-only binary the call to `Checksum`'s `rounded_rect` is
inlined into it). Printed by `just firmware-delta dfb72c5
firmware_interactive=400`, the task's bound, with `firmware_interactive`
at 18,804 B of headroom. Rewritten by M82/T82.3 (`Style.background_fill`
and `ops::fill` at every border site): **+156 B** on `firmware`, **+288 B**
on `firmware_interactive`, **+220 B** on the other two, `.rodata` +20–32;
the attribution is its own section below. Printed by `just firmware-delta
22ce8f8` (K4's default, `firmware_interactive=1000`), with
`firmware_interactive` at 18,516 B of headroom. Re-measured by M82/T82.4
(M82a's close, docs only): Δ 0 on all four (`just firmware-delta 975b9cb
firmware=0 firmware_interactive=0 firmware_bind=0 firmware_cascade=0`).
Rewritten by M82/T82.5 (`Painter::path`, a required method, so the
firmware's `Checksum` implements it): **+64 B** on `firmware`, **+68 B** on
the other three, `.rodata` **+4** (the vtable slot), all of it
`Checksum::path` (66 B) by a symbol diff. D3 accepts paths as firmware
growth. Its first version linked **956 B**, every field folded through
inlined per-byte `fold`s, and a ten-value `f32s` 964 B, unrolled; one call
to the out-of-line `r`, shaped like `shadow`'s, is the 66. Printed by
`just firmware-delta a77cc52` (K4's default, `firmware_interactive=1000`),
with `firmware_interactive` at **18,448 B** of headroom (K82b's floor
1,024). M82/T82.6 (GPU path masks) changed no linked code: Δ 0 on all four.
Rewritten by M82/T82.7 (`TextMeasure::outline`, a **provided** method, so
the firmware's `BakedFace` takes the default): **+8 B** `.text` on all four,
`.rodata` **+4** (the vtable slot), all of it the default
`fulgurite::cx::TextMeasure::outline` (8 B, answering `false`) by `nm`.
It is in neither D3's nor D6's list, so it is reported to the owner here,
under K4's 1,000 B cap at 8 B. Printed by `just firmware-delta 8db6ba5`
(K4's default, `firmware_interactive=1000`), with `firmware_interactive` at
**18,440 B** of headroom. M82/T82.8 (`VectorText`, behind the widgets'
`alloc`) changed no linked code: Δ 0 on all four (`just firmware-delta
996c878 firmware=0 firmware_interactive=0 firmware_bind=0
firmware_cascade=0`). Re-measured by M82/T82.9 (M82b's close, docs only):
Δ 0 on all four (`just firmware-delta 291e5d5 firmware=0
firmware_interactive=0 firmware_bind=0 firmware_cascade=0`). At M82b's
close the `outline` slot stays what T82.7 recorded: in neither D3's nor
D6's list, within K4, reported to the owner and not accepted growth
(`docs/results-paint-vocabulary.md`, "M82b's kill rules, at its close").
M83/T83.3 (the shader bracket, behind the core's default-off `shader`,
owner decision D3) changed no linked code: Δ 0 on all four (`just
firmware-delta a4080ea firmware=0 firmware_interactive=0 firmware_bind=0
firmware_cascade=0`), by construction, since with the feature off neither
the variants nor the two `Painter` methods exist. Its injection, `ShaderId`
and both provided methods ungated, prints **+52 B** `.text` on `firmware`
and **+24 B** on the other three, `.rodata` **+8** on all four (the two
vtable slots), so the comparator sees them (K83b,
`docs/results-shader.md` T83.3).
Every M83 and M84 task and M85/T85.0 changed no linked code (Δ 0 on all
four, each in its own commit and results doc). Rewritten by M85/T85.1
(`Length::Flexible` and the derive's scan 2 as one body run in two
rounds): **+484 B** on `firmware` and `firmware_cascade`, **+436 B** on
`firmware_interactive` and `firmware_bind`, `.rodata` +0. By a symbol diff
of `firmware_interactive`: `ops::Round::limits` **+300** (out of line on
purpose, so the per-field body carries no branch on the round), the
three-field `DeviceControls` row's `layout` **+232**, the eight-field
`DeviceUi` column's **−48**, and −8 to −24 in four leaf `layout`s from
code moving. It is in neither D3's nor D6's list (it is not a `Painter`
method); it is reported to the owner here, under K4's 1,000 B cap and
K85d's cumulative 1,024 B. Printed by `just firmware-delta a21135b` (K4's
default) and `just firmware-delta a21135b firmware_interactive=1024`
(K85d), with `firmware_interactive` at **18,004 B** of headroom; the
spellings that did not fit are in `docs/plan-layout-input.md`, "What
building found".
M85/T85.2 (`Pin`) changed no linked code (Δ 0 on all four). M85/T85.3
(`Event::Visibility`, `NodeDesc::WATCHES_VIEW` and the host's visibility
pass, which no firmware links) moves `firmware_interactive` by **−4 B**:
by a symbol diff, `pass::dispatch` **−6**, its `Event` match recompiled
around the new variant, and alignment; the other three +0, `.rodata` +0
(`just firmware-delta ad18045`). K85d's cumulative is **+432** of 1,024
against `a21135b`.
`fix(T15.0)` — a popup inside an arena deferring its item-local index,
found by M85/T85.6 and fixed after T85.7 — moves all four by **+8 B**
`.text` and **+4 B** `.rodata`: by a symbol diff of
`firmware_interactive`, `Painter::in_arena`'s provided no-op body **+6**
(and 2 of alignment), and its vtable slot. No firmware calls it — only
`List`, `Repeat` and `Dyn` do, and none of them links without `alloc` —
and `Node::arena_node` is behind `alloc` with them, so it links nothing
(`just firmware-delta b6163e5`, K4's default). K85d's cumulative is
**+440** of 1,024 against `a21135b`.
Rewritten by M86/T86.1 (`Style.transition`, `NodeState.pointer_mix` and
the blend in `ops::shaded`, behind the core `transitions` feature the
firmware does not enable): **+40 B** on `firmware`, **+60 B** on
`firmware_interactive`, **+36 B** on `firmware_bind`, **+44 B** on
`firmware_cascade`, `.rodata` +0, inside K86a's bounds (64 / 96 / 64 / 96,
`NodeState` having grown). By a symbol diff, copy and offset changes
only: `_start` +44 to +48 (the wider state array's stack offsets), the
fixture's `place` +8 to +12 and `pass::next_focusable_in` /
`prev_focusable_in` / `sole_focusable` / `dispatch` +8 to +16 (the 88 B
stride), every `type_defaults` −2 to −12 (`Style`'s new byte filling its
slot lets the default be stored in fewer words), and `cascade_range` **+2**
(`Patch::apply_to`'s new branch, against its 32 B allowance). No blend
symbol links. Printed by `just firmware-delta db138c0 firmware=64
firmware_bind=64 firmware_cascade=96 firmware_interactive=96`, with
`firmware_interactive` at **17,940 B** of headroom; with `transitions`
added to the fixture's `fulgurite` line (K86a's injection) the same
invocation prints +324 / +344 / +320 / +328 and fails all four.
Rewritten by the T85.1 stack fix (`fix(T85.1)`, after M86/T86.1): **+168 B**
on `firmware` and `firmware_cascade`, **+180 B** on `firmware_interactive`,
**+184 B** on `firmware_bind`, `.rodata` +0. By a symbol diff of
`firmware_interactive`: `ops::Round::limits` **−300**, `ops::round_limits`
**+220**, `ops::round_takes` **+30**, `DeviceUi`'s `layout` **+196** and
`DeviceControls`' **+34** (two calls per field where there was one). It
buys back 48 B of stack per derived level ("The stack, measured", above).
Printed by `just firmware-delta e77b7b2` (K4's default), with
`firmware_interactive` at **17,760 B** of headroom.
Rewritten by M90/T90.2 (a secondary button stops in dispatch before
pass 1; `docs/results-desktop-integration.md` T90.2): **−4 B** on
`firmware_interactive`, +0 on the other three, `.rodata` +0. The filter
links (it is in `pass::dispatch`, which that binary calls) and its hover
update is the move's own, now one function, so the dedup pays for the
branch; the context request is behind `std`. Printed by `just
firmware-delta baa18ce firmware=0 firmware_interactive=256` (K90a), with
`firmware_interactive` at **17,764 B** of headroom.
Rewritten by M90/T90.4 (`Event::Menu`, the menu tables and the context
menu; `docs/results-desktop-integration.md` T90.4): **+12 B** on
`firmware_interactive`, all of it in `pass::dispatch` (5,396 → 5,408 B by
`nm`: the `match` over `Event` re-laid for its new variant), +0 on the
other three, `.rodata` +0. No menu code links: `Node::take_menu`, the
host's hook and both widgets are behind `std`, and `fulgurite::menu` is
data. Printed by `just firmware-delta cad8edc firmware=0
firmware_interactive=256` (K90a), with `firmware_interactive` at
**17,752 B** of headroom. (T90.3 moved no byte, so it has no column.)
M80a's column is T80.0–T80.3, as K80b bounds it.

| binary | `.text` | of 81,920 | headroom | `.rodata` | `.text` at `553fa5e` | T80.1 Δ | T80.2 Δ | T80.3 Δ | T80.5 Δ | M80a (K80b) | T81.1 Δ | T81.2 Δ | T81.3 Δ | T81.5 Δ | T81.6 Δ | T82.1 Δ | T82.2 Δ | T82.3 Δ | T82.5 Δ | T82.7 Δ | T85.1 Δ | T85.3 Δ | T15.0 fix Δ | T86.1 Δ | T85.1 stack fix Δ | T90.2 Δ | T90.4 Δ |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `firmware` | 31,306 | 38.2% | 50,614 | 13,348 | 28,616 | +56 | +630 | +224 | +60 | **910 of 1,024** | +0 | −220 | +0 | +860 | +0 | +16 | +136 | +156 | +64 | +8 | +484 | +0 | +8 | +40 | +168 | +0 | +0 |
| `firmware_interactive` | **64,168** | **78.3%** | **17,752** | 21,890 | 61,922 | **+52** | **+802** | **+296** | **+116** | **1,150 of 1,536** | +0 | **−240** | +0 | **+844** | **−708** | **+16** | **+16** | **+288** | **+68** | **+8** | **+436** | **−4** | **+8** | **+60** | **+180** | **−4** | **+12** |
| `firmware_bind` | 34,678 | 42.3% | 47,242 | 13,952 | 32,008 | +56 | +678 | +248 | +56 | — | +0 | −220 | +0 | +860 | +0 | +16 | +16 | +220 | +68 | +8 | +436 | +0 | +8 | +36 | +184 | +0 | +0 |
| `firmware_cascade` | 33,398 | 40.8% | 48,522 | 14,136 | 30,644 | +56 | +730 | +236 | +60 | — | +0 | −220 | +0 | +860 | +0 | +16 | +16 | +220 | +68 | +8 | +484 | +0 | +8 | +44 | +168 | +0 | +0 |

**M91, against the reviewed commit** (`docs/plan-review-fixes-26ff183.md`,
2026-10-14). Printed by `just firmware-delta 26ff183` at `146de8f`, the
close of M91's group 2. Each task stayed inside K4's 1,000 B on
`firmware_interactive` when it landed. Together they moved the paint-only
headline by 1.89%, past `check_text.sh`'s 1% tolerance, and the group 2
CI run (`ci 146de8f`) refused the stale headline, as that check exists
to do.

| binary | `.text` at `26ff183` | `.text` at `146de8f` | Δ | `.rodata` Δ | of 81,920 | headroom |
|---|---:|---:|---:|---:|---:|---:|
| `firmware` | 31,306 | **31,898** | +592 | +0 | 38.9% | 50,022 |
| `firmware_interactive` | 64,168 | **64,988** | +820 | +0 | 79.3% | 16,932 |
| `firmware_bind` | 34,674 | **35,310** | +636 | +0 | 43.1% | 46,610 |
| `firmware_cascade` | 33,398 | **34,090** | +692 | +0 | 41.6% | 47,830 |

**At M91's group 5 close** (2026-10-15, `bc67d76`), after
R-core-pass-6 moved a stray `#[inline]` off `hide_subtree` (−204 to
−320 B), `just firmware-delta 26ff183` reads:

| binary | `.text` at `26ff183` | `.text` now | Δ | `.rodata` Δ |
|---|---:|---:|---:|---:|
| `firmware` | 31,306 | **31,694** | +388 | +4 |
| `firmware_interactive` | 64,168 | **64,428** | +260 | +4 |
| `firmware_bind` | 34,674 | **34,994** | +320 | +4 |
| `firmware_cascade` | 33,398 | **33,886** | +488 | +4 |

The largest single costs on `firmware_interactive`, from the tasks' own
`just firmware-delta HEAD~1`:
- R-macros-3: +612. A derived row, column or flow asks each child's
  seed whether it takes space.
- T91.10, R-core-event-3: +236. The disabled guard on `Event::Action`.
- R-core-style-3: +100. Spacing repair.
- T91.9's preedit commit: +28. R-close-3: +20.
- T91.13, R-core-event-8: −212. A press goes through `track_hover`.
- R-l-30 (T91.74, 2026-11-12): **+68** on each of the four, `.rodata`
  +0, from `just firmware-delta 622daffc`. `BakedFace::shape` starts a
  new line at a `'\n'`. After it the paint-only `firmware` links 31,770 B,
  0.24% off the headline above.

**T82.3's cost, from a symbol diff of the two builds** (attributions, not
a partition): `ops::fill` **+312** in all four — the index check, the
`Painter::fills` lookup through the vtable, the entry's copy, the
disabled fade and the `gradient` call; its call sites in `Label`,
`Button` and `TextInput` paint about **+32–40** each and the derive's
container paint +16; on the two binaries that cascade a sheet
`cascade_range` **+66** (`Patch::apply_to`'s new branch); `Checksum::fills`
+10; every `type_defaults` +4–12 (the wider `Style`); and about −150 in
`_start` and −30 to −76 in the fixture's derived `layout`/`place` from
code moving with the larger `Style` copies. `.rodata` +20 (the paint-only
and bind binaries) and +32 (the two that also carry the `Patch` table).
**Neither the call sites nor `ops::fill`'s body is in D3's or D6's list**
(D6 accepts the `fills` getter, which is the 10 B): they are reported to
the owner here, under K4's 1,000 B cap at 288 B. At M82a's close (T82.4)
they are recorded as part of the accepted `fills` feature, the getter's
call sites and body together, unless the owner says otherwise
(`docs/plan-paint-vocabulary.md`, "What building found").

**T80.3's cost, from a symbol diff of the two builds**: `text_limits` (the
room `Label` now measures against, its own width less its padding:
M80/T80.2's carried defect, fixed here) about **+120**, `measure_label`
+66 and the `Label`/`Button`/`TextInput` layouts a few bytes each (the key's
`flow` word now carries the overflow byte), every `type_defaults` about +4
(the `overflow` byte in each default `Style`), and on the two cascading
binaries `Patch::apply_to`'s new branch. `.rodata` +0. Printed by `just
firmware-delta 3b99585` (K4's default, `firmware_interactive=1000`), and
M80a's total by `just firmware-delta 845de0c firmware=1024
firmware_interactive=1536` (K80b): **+910 B** and **+1,150 B**, both under
their bounds, after the fallback above; the same invocation without it
would have printed +2,710 B on `firmware`.

**T80.2's cost, from a symbol diff of the two builds** (inlining moves
code between symbols, so these are attributions, not a partition):
`cx::measure_spaced` **+332** (the line count, the pitch and the ceiled
new-line size, linked by `Label::layout`), `__aeabi_memclr8` **+174**
(newly linked, with one caller: `Panel::new`, zeroing the default tree,
whose layout the wider memo structs changed),
`LineCount`'s `cluster` +18 and `GlyphSink::is_full` +8 (its vtable), and
on the two binaries that cascade a sheet `cascade_range` **+102**
(`Patch::apply_to`'s new branch and the ratio's round to sixteenths); the
rest is a few bytes across `Label::layout`/`paint`, `Button::layout` and
`record_painted`. `.rodata` +20–44 B is the wider `Patch` in the
embedded sheet and the vtable. Printed by `just firmware-delta 076ae16`
(K4's default, `firmware_interactive=1000`): under the per-task cap.

**T80.1's +52–56 B is a twelfth of what the plan expected.** The plan
cited T27.1's +676 B paint-only cost for a required method plus a field
(M27, a border: a new `Cmd` variant, its painter body and its fold in
every painter). T80.1 adds a vtable slot (`text_spaced`) beside one that
became a provided forward (`text_weighted`), and one byte folded by
`Checksum::text_spaced`; nothing in the firmware paints a second line, so
the re-placement code is in `fulgurite-shell`, which the firmware does
not link. Printed by `just firmware-delta 845de0c
firmware_interactive=1000` (K4's per-task cap, 1,000 B, on
`firmware_interactive`), `.rodata` +4 B on each.

A task's cost is measured by `just firmware-delta <parent>`, which builds
the four at the parent commit and at the work tree and fails a per-binary
bound by name; `check_text.sh`'s 1% headline tolerance is about 280 B of
the paint-only binary and cannot say "unchanged".

### Grapheme editing is behind `alloc` — M45/T45.5

The editors step by extended grapheme cluster through
`unicode-segmentation`, an optional dependency of `fulgurite-widgets`
enabled by its `alloc` feature. **The leaf firmware's `.text` did not
change**: 27,964 B before and after (`scripts/check_text.sh`), because
`fixtures/embedded` takes neither `std` nor `alloc` and its `TextInput`
keeps stepping by `char`. The alloc tier has no linked binary in this
repository to measure; on the host, `examples/counter-window` (which has
a `TextInput`) links **6,962 B** of `unicode_segmentation` symbols —
tables and cursor — in release, x86-64. That is the tier's price for
Backspace removing a whole flag.

## M45/T45.12 — the baked face wraps at the space, measured 2026-09-26

`BakedFace::shape` moved a word that would overflow whole to the next
line, instead of breaking it mid-word (R10-F10). Measured with `just
firmware-size`, before and after on the same toolchain, by swapping
`font.rs` on either side of the same link:

| | `.text` | `.rodata` |
|---|---:|---:|
| before (`0091266`) | 27,024 | 12,860 |
| **after T45.12** | **27,332** | **12,860** |
| Δ | **+308** | **0** |
| *the first version, rejected* | *31,590 (+4,566)* | *15,634 (+2,774)* |

The first version found the word's end with `text[byte..].split(' ')`.
A slice and a `split` link `str`'s pattern machinery and the panicking
char-boundary check, neither of which the firmware had; the kept version
clones the `char_indices` iterator and sums advances to the next space.
**The plan left the choice (a buffer or a first pass) to `.text`, and
the choice of how to write the first pass was fifteen times the cost of
the pass itself.** `scripts/check_text.sh`: 27,332 B of 65,536, 41.7%.

## M46/T46.1 — the text hash, measured 2026-09-26

`.text` **+400 B**, measured on M46's own base: 27,024 → 27,424. On the
merged tree, after T45.12's 27,332, it is **27,732 B**, the headline
above (+308 + 400 = +708 over 27,024, exactly). All of it is
`Button::layout` (848 → 1,248 B): the fixture's `Button` keys its
`FoldedText` memo on `display::hash_bytes`, inlined, where it used to
fold byte by byte. The fixture links no `Recording`. RAM is unchanged —
the memo's key is a `u64` either way. The kill rule that judged it, K3,
and the rest of the measurement are in `docs/results-retention.md`,
"What a text hash guarantees".

**The plan predicted this could not move, and was wrong.** `nm` on the
firmware showed no `FoldedText` symbol, which read as "not linked"; it
was inlined into `Button::layout`. A symbol search is evidence of
absence only for a function that is not inlined, which is the same
lesson as the `#[no_mangle]` static that the linker dropped (M15): the
quantity has to be *measured*, not looked up.

## M45 — the headline re-measured, 2026-09-27

After all of M45 had merged (T45.0–T45.12), `just firmware-size` gave
`.text` **27,732 → 27,968 B (+236)**, `.rodata` 12,860 → 12,880 (+20), and
flash 41,065 B. That drift sat 0.85% inside check_text.sh's 1% tolerance,
so no gate asked for it. It was re-measured when M45 closed, because a
headline left near its tolerance hands the next branch a failure that
branch did not cause. T45.6, the last task, moved `.text` by 0 B
(measured with and without it). The +236 belongs to M45's earlier
tasks, taken together; no per-task split was measured.

