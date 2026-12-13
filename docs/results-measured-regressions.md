# M101: where the bytes and the microseconds went

> **Live results** for `docs/plan-measured-regressions.md` (M101). Every
> figure M101 measures is stated here and cited elsewhere. Started
> 2026-12-13.

## T101.0 — the attribution table (2026-12-13)

**How it was measured.** `just size-diff c2f8a505 2f242306 minimal` and
`... mobile` (`scripts/size_diff.sh`): each consumer built at M92's close
and at M100's last commit, in detached worktrees under `target/m101/`, with
a target directory per commit, under Cargo's default `release` profile, the
profile every consumer ceiling was measured on (Q4 (a)).

- **The recipe was shown working first, on a change with a known answer.**
  Over T64.12's `ff902eeb` against its parent, it read **+6,016 B** of
  `.text`, exactly the figure `docs/results-embedded.md` records for "T64.12's
  decorated text run and its font metrics". It named the symbols that commit
  added (`Painter::text_run` on four painters, `text::decoration_of`) and the
  ones it grew (`FontStack::build`, `place_run_into`).
- **Both sides reproduce the recorded figures byte for byte:**
  - `minimal` `.text`: 2,865,398 B at `c2f8a505` and 2,938,214 B at
    `2f242306` (`docs/results-consumers.md`, "At M100's close");
  - the mobile library: 2,281,880 and 2,421,056 B.

### Sections

| | `minimal` at `c2f8a505` | at `2f242306` | delta | mobile library at `c2f8a505` | at `2f242306` | delta |
|---|---:|---:|---:|---:|---:|---:|
| file | 5,772,496 | 5,905,136 | +132,640 | 2,281,880 | 2,421,056 | +139,176 |
| `.text` | 2,865,398 | 2,938,214 | **+72,816** | 1,168,426 | 1,240,250 | **+71,824** |
| `.rodata` | 311,504 | 337,936 | +26,432 | 192,808 | 230,920 | +38,112 |
| `.eh_frame` | 342,980 | 348,232 | +5,252 | 138,760 | 142,768 | +4,008 |

### By crate (code symbols, first path segment of the demangled name)

| crate | `minimal` | mobile |
|---|---:|---:|
| `fulgurite` | +45,038 (80,496 → 125,534) | +45,178 |
| `fulgurite_shell` | +21,325 (125,004 → 146,329) | +21,032 |
| `fulgurite_widgets` | +780 | +5,406 |
| `fulgurite_winit` | +2,855 | +2,826 |
| `core`, `alloc`, `std` | +4,404 | −694 |
| `ttf_parser` | −2,309 | −2,274 |
| the application | +1,247 | +1,413 |

**The growth is the framework's own code, the same in both consumers.**

- **`fulgurite` +45 KB.** The `.lss` cascade's new phases account for
  most of it, all new since M92: `restyle_states` 7.9 KB,
  `restyle_widget_states` 5.5 KB, `disabled_phase` 1.7 KB, `row_looks`
  1.5 KB, `compound_matches` 1.1 KB, `dyn_walk`, `named_bits` (M62's
  states and compounds, M64's rows and `:disabled`). Beside them:
  - `text::grapheme_end` 1.6 KB (M99b);
  - `pass::reveal` 1.2 KB (M95b);
  - `Cmd::is_finite` 1.0 KB (M98d);
  - `text::decoration_of` 1.0 KB (T64.12);
  - the frame driver's `pump` and `intake`, +2.5 KB together.
- **`fulgurite_shell` +21 KB.** Mostly M99b's shaping: `FontStack::prepare`
  +3.2 KB, `place_run_into` +1.9 KB plus a closure, `shape_into`,
  `shape_lent`. Beside it, M97c's `FontStack::from_source_saying` and the
  glyph run store's decay (M97d).
- **`.rodata` +24 KB of named data, all in `fulgurite::ucd`.** M99/T99.11
  added three Unicode tables: `GCB` 16,632 B, `INCB` 5,676 B and
  `EXTENDED_PICTOGRAPHIC` 1,248 B. Mobile's other +14 KB of `.rodata` is in
  unnamed literals, which `nm` cannot attribute.

### Classified (the plan's four kinds)

| kind | what | bytes | trim |
|---|---|---:|---|
| capability | the cascade's phases (M62, M64), shaping and graphemes (M99b), reveal (M95b), finiteness (M98d), decorations (T64.12) | about 66 KB of `.text` | none: the owner's ruling (Q2) |
| table | `ucd::GCB` and `ucd::INCB` as 12-byte `(u32, u32, u8)` rows | 22,308 B of `.rodata` | **T101.2a**: one `u32` per boundary, `(start << 4) \| class`, packs them to 10,560 B (−11,748 B) |
| duplicated instantiation | `Patch::apply_to` (two copies, 1,612 and 1,506 B) and `fulgurite_winit::translate::window_input` (two copies, +1,209 B): large non-generic functions marked `#[inline]`, which without LTO are code-generated in every codegen unit that calls them | 2,715 B of `.text` | **T101.2b**: drop the two `#[inline]`s |
| duplicated instantiation | `drop_in_place<session::Local<..>>`, two copies (2,863 and 3,223 B) | 2,863 B | none planned: drop glue per codegen unit, not something a source attribute decides |
| leaked | none found: neither release build links a symbol of `fulgurite_agent`, `accesskit`, the reload crate or the test hooks; the one name containing `observe` is `<Incremental as Retention>::observe`, paint retention's, not the dev feature's | 0 | — |

In all, our crates link 38 names more than once in `minimal`, for 3,370 B
beyond their first copies, and 40 names in mobile, for 3,696 B. Apart from
the two above, every one is under 125 B: provided trait methods
(`Node::arena_node`, `Painter::text`), instantiated once per widget type.

**What the trims can and cannot do.**

- T101.2a moves `.rodata`. The package shrinks, and so does the desktop
  file. The desktop's **`.text`** ceiling does not move.
- T101.2b gives back about 2.7 KB of `.text` in each consumer.
- The desktop's `.text` is 21,792 B over its ceiling. So after both trims,
  about 19 KB of it is capability, which goes to the owner (Q2 (a)).

### Standing cost, not growth: the Wayland message builder

smallvec's Extend::extend is the largest single function name in
`minimal`: **343,904 B in 236 copies**, 11.7% of `.text`, unchanged since
M92. A rebuild with `-C symbol-mangling-version=v0` names every type
argument. **235 of the 236 copies are
smallvecs of wayland_backend's protocol arguments (Argument<ObjectId, i32>)**, one
per message arity that `wayland-client` builds, and the last is a registry
argument. None of it is fulgurite's. The mobile library has none of it.
It is recorded here as an upstream observation, outside M101's scope
(plan §5).

## T101.2 — the trims, judged by K101.1 (2026-12-13)

Each trim was measured commit against commit with `just size-diff`. K101.1
is judged per section (plan §2): each trim must reach half of the bytes
T101.0 expected for its row, move no firmware by more than K4, and leave
`pump (Host)` within +2% beside the parent.

| trim | commit | expected | `minimal` | mobile library | holds |
|---|---|---:|---:|---:|---|
| T101.2a, the grapheme tables packed | `4223bcf3` | −11,748 B `.rodata` | `.rodata` **−11,720**, `.text` −224 | | yes |
| T101.2b, `Patch::apply_to` and `window_input` compiled once | `4ef992d0` | −2,715 B `.text` | `.text` **−1,456** (half: 1,357), `.rodata` −224 | | yes, by 99 B |
| both | `442c7679..4ef992d0` | | `.text` 2,938,214 → **2,936,534** (−1,680), file −14,040 | 2,421,056 → **2,408,136** (−12,920): `.text` −1,296, `.rodata` −11,976 | |

- **T101.2b's symbols shrank by 2,876 B, but `.text` only by 1,456 B.**
  `window_event_dyn` (1,051 B) and `window_input_dyn` (103 B) replace two
  copies of 1,209 B, and `apply_to` keeps one copy of 1,506 B. The rest of
  the difference went to the call sites and to alignment.
- **T101.2a does almost nothing for the package.** The unaligned package
  shrank 922,285 → 921,299 B (−986 B), and the aligned one is unchanged at
  930,147 B, because the archive pads to 4,096 B steps. Deflate had already
  squeezed the old rows, which were mostly zero bytes. As installed, the
  library is 12.6 KB smaller.
- **No firmware moved:** `just firmware-delta 442c7679` reads +0 B of
  `.text` and `.rodata` on all seven. The tables are linked by no firmware,
  and fat LTO decides `apply_to`'s inlining for itself.
- **`pump (Host)` beside the parent:** 72.90 → 72.15 µs (−1.0%), eight
  runs a side, interleaved on P-core 2, at a load of 6.8 to 5.1. The whole
  arm's count is 116,234,107 → 116,244,689 instructions per frame
  (+0.009%).
- **Renders and drives:** neither trim changes what is drawn. Every test of
  the core and window crates passes, including the grapheme oracle over
  7.6 million strings. `just ci` at M101a's close runs the rest.

**What is left over the ceilings: the default `.text` is 2,936,534 B,
+20,112 B over 2,916,422; the package 930,147 B, +60,778 B over 869,369.**
That is capability (T101.0) and goes to the ruling (T101.5, Q2 (a)).

## T101.1, T101.3–T101.5 — the profile, the gate and the ruling (2026-12-13)

- **T101.1, the profile.** Every consumer ceiling is judged on Cargo's
  `release`, because `cargo apk build --release` builds the package with
  it. The `size` profile is printed beside it, for information (Q4 (a);
  `docs/results-consumers.md`, "The size ceilings"):
  - `minimal` `.text` 1,761,078 B, against `release`'s 2,936,534 B;
  - the package 639,331 B, against 930,147 B.

  `cargo apk` takes `--profile size`, with its keystore named
  CARGO_APK_SIZE_KEYSTORE (cargo-apk's variable, not this repository's).
- **T101.5, the ruling.** By Q2 (a), the ceilings are the figure after the
  trims at `4ef992d0` plus 2%, T92.5's rule: **2,995,264 B** of `.text`
  and **948,749 B** of package. They are recorded with this document's
  attribution in `docs/results-consumers.md`, "The size ceilings
  (M101/T101.3)".
- **T101.3, the gate.** `just consumer-sizes` (`scripts/check_consumer_sizes.sh`,
  in `check-extra`) reads those rows and never re-anchors.
  - **Red**, with real growth planted in this session:
    - `a11y` in `minimal`'s manifest: 5,850,006 B, 2,854,742 B over,
      `zbus` and `accesskit_unix` named in the failure;
    - the agent in the package's default features: 1,331,555 B,
      382,806 B over, `fulgurite_agent` named.
  - **Green** on the restored tree, before and after: −58,410 B and
    −18,602 B.
  - **The desktop leg's plant** (`scripts/selftest/plants/build/consumer-sizes-a11y.sh`)
    runs red through the selftest runner, with its baseline green. The
    package leg has no plant: a selftest copy need not have the NDK.
- **T101.4, each close prints its growth.** Every run of the gate prints
  the growth since the figure its ceiling was set from. Every close's
  `check-extra` log (`target/ci/logs/<sha>/`) therefore says what that
  milestone added, while the ceiling still holds.
- **A size depends a little on the checkout's path.** The same sources
  read 2,936,534 B of `.text` in `target/m101/`'s worktree and 2,936,854 B
  in the main checkout: 320 B, about 0.01%. The likely cause is that the
  path enters the hashes that split code into codegen units, and so the
  inlining. The first gated run prints it as "320 B since". It is
  0.55% of the desktop's headroom.

## T101.6 — the bisect recipe, shown working (2026-12-13)

`just stage-bisect <good> <bad> "<row>"` (`scripts/stage_bisect.sh`)
builds the frame arm's `observe` build at each commit, each in its own
worktree and target directory. It runs the arm pinned to P-core 2, under
the bench lock.

**What judges a step: the row's own figure.** That figure is the arm's
minimum over 200 frames. The two commits are interleaved run by run,
eight runs a side, and their medians compared. A midpoint is blamed when
it is at least half the step over the good commit.

**Instructions are printed beside it, for the whole arm.** The arm's rows
run in one process with no switch to start and stop a counter, so a row
cannot be counted alone (plan §7). The count is
`perf stat -e cpu_core/instructions/u` at 100 and at 200 frames,
differenced so that start-up cancels. Pinned, it repeats to within about
10 ppm: 11,185.75M, 11,185.77M and 11,185.86M instructions at 100 frames,
from three runs of one binary.

- **It names a planted culprit.** Three scratch commits on `7b5848e6`
  were built: a harmless one, one with a spin inside `+paint`'s timed
  region (`81ceeddf`), and another harmless one. Bisecting them for
  `+paint`, at a load of 4.5 to 5.0:
  - the step was 42.85 → 50.25 µs (+17.3%);
  - the midpoint `81ceeddf` read +6.90 µs against a half-step of 3.70,
    and was blamed;
  - the harmless commit before it read +0.25, and was cleared;
  - the result was `81ceeddf`.
- **It refuses a commit whose arm does not build, and names the range
  left.** Over `7b5848e6..196ea442`, the midpoint `4950c286` carries a
  `compile_error!`. The recipe stopped there with "the culprit is in
  7db50c47..196ea442 (3 commits in all)" and exited 1, rather than skip
  the commit. The same run printed the instruction count beside each
  reading: 116,237,904 instructions per frame at the good commit and
  116,472,817 at the bad one, the planted spin's +234,913.
- **Its first spelling of the event counted nothing.** On this kernel's
  perf, `cpu_core/instructions:u/` is a syntax error, and a probe of
  `true` run without pinning can land on an E-core. The recipe spells it
  `cpu_core/instructions/u` and pins the probe to the P-core it measures
  on.
