# Targeted review round, at `a78486f0` (2026-12-06)

The eighth review ("R8"), and the first **targeted** round rather than a
whole-repository pass. It is the round `docs/plan-review-fixes-f0cbf519.md`
§3 queued over R7's unread list (`docs/results-review-f0cbf519.md` §5),
triggered by M98a's close (`a78486f0`, the commit that records `just
ci-verify db37929e`). It reviewed and built nothing; its probes are under
`target/review-probes/r8-*` and are not committed. Its findings are a new
review's, not `R-m-close` members, and its fixes need their own plan (§7).

## 1. Method and counts

- **Scope.** R7 §5's "What nobody read" list, and three of its five
  seams: seam 1 (the agent audit's probe against widget caches), seam 2
  (a live-reloaded `.lss` against the cascade under `Boundaries`) and seam
  4 (scale other than 1 against widgets). Six areas, one reviewer each:
  hot reload end to end, the agent's internals, text shaping (the shell's
  `text.rs` and `fulgurite-text` past `place_line`), the core frame
  internals with seams 2 and 4, the rest of the shell with the platform
  surfaces, and the gates nobody had injected into.
- **Six reviewers** who could build and probe, each on a private display
  where it needed one (the reload reviewer drove a live window on its own
  Xephyr; the others needed none). Each worked from a copy of
  `a78486f0` or from probes outside the tree, with its own target
  directory.
- **Three skeptics**: A for shell, agent and gates; B for reload and
  text; and the coordinator for the core area, which had one S4 and was
  judged by reading `crates/fulgurite/src/repeat.rs:1124-1130` at
  `a78486f0`. The skeptics re-ran the probes from a clean `git archive`
  copy where they could, and grepped R1–R7 and the M91–M98 plans for each
  mechanism. **Nothing was refuted, and nothing was already known.** One
  finding, R-n-shell-5, is confirmed in part; only its half that stood is
  kept. One earlier finding is reopened under its own id (§5).
- **27 findings stand. No S0 or S1. 6 S2, 14 S3, 7 S4.** The severities
  are the skeptics'; eight were lowered and none raised (each entry in §4
  says from what and why). Before the skeptics the count was 10 S2, 14 S3
  and 3 S4.
- **24 were shown by a probe.** Three were confirmed by reading only:
  R-n-reload-5 (the GPU leg was not built), R-n-agent-6 and R-n-shell-5.
  Each of these must be shown red before it is fixed, or recorded as NOT
  REPRODUCED.
- **The round was interrupted by a usage limit for two days** after the
  reviewers had filed, and resumed with the core reviewer's file and the
  skeptics. Nothing was re-reviewed at a later commit: every finding is
  at `a78486f0`.
- **Ids are `R-n-<area>-<k>`** (R-m-* is R7's), numbered as the reviewers
  numbered them: the round's own `R8-agent-3` is R-n-agent-3.

| Area | S2 | S3 | S4 | Total |
|---|---|---|---|---|
| reload | 0 | 3 | 2 | 5 |
| agent | 2 | 3 | 1 | 6 |
| text | 2 | 4 | 0 | 6 |
| core | 0 | 0 | 1 | 1 |
| shell | 1 | 2 | 2 | 5 |
| gates | 1 | 2 | 1 | 4 |
| **Total** | **6** | **14** | **7** | **27** |

## 2. Verdict per area

Each reviewer gave one, against the goals its area serves.

| Area | Verdict | What held |
|---|---|---|
| Hot reload (trustworthy hot reload) | **partly met** | Every swap driven held. `just window-reload-demo`'s sequence (reload-app v1 to v4 through a panicking boot and a growing build, chain-app v1 to v2) passed headless. `just hot-window-drive`'s `hot` leg passed on a live window: edit-to-swap 1.20–1.40 s, a planted panic shown and cleared, a failed build refused. The ABI stamp, the build copies and the error bookkeeping read sound. RSS grew 17,823 kB per reload over three reloads, against `docs/step4-hot-reload.md`'s recorded figure; it was observed, not filed. |
| Agent (the agent sees what the window shows) | **partly met** | **Seam 1 held under reading**: the audit's re-layout context carries the host's measure, scale, density and palette, and the fields it lacks (`viewport`, `state`, `fill_span`) are read by no leaf it re-lays out (`cx.viewport` only by `Popup`, `cx.state` only by `Repeat`, both containers the probe skips). So attaching the agent changes no frame beyond the documented D12 repair. What fails is the other direction: what the agent reports is narrower than what the window shows (theme A). |
| Text (Complex shaping is correct) | **partly met** | The shaper's structure (bidi levels, UAX #14 breaking, source-order clusters with two insertion points) is sound and gated on the cases it was built for. Complex is correct for single-script Hebrew, Arabic and Devanagari lines, and not yet for mixed or joiner-bearing text (theme B). |
| Core frame internals, seams 2 and 4 (bounded invalidation) | **met on everything driven** | A differential over the whole widget catalogue (about 75 widgets) under `Boundaries<256>` with Incremental retention, against Rebuild and `Everything`, at scales 1, 1.25, 1.5 and 2, buffer ages 1 and 3, the block stand-in and the pinned DejaVu face, with hover, press, keys, wheel, a mid-session sheet with arena-reaching and state rules, a palette change, 40 Tabs and a DataGrid row sweep: **0 of 712 steps differ (block) and 0 of 702 (face)**, in pixels, in every `NodeState` field and in every node's `Style`. The harness was shown to fail: skipping one damage region gives 6,192 differing pixels on the first hover; 217 of the 712 steps damaged something. With Streaming retention: 0 differing steps. A host that changed scale, sheet or palette mid-session against one built fresh in the final configuration: 0 pixels and 0 layout nodes differ (the two sheets differ from each other by 362,706 pixels). Logical layout and hit tests at scale 1 against scale 2: 0 differ. One S4 (R-n-core-1). Speed was not measured. |
| Shell and platform (desktop reach, resources, accessibility) | **partly met** | **The band painter differential held**: 20,000 random command lists (rect, rounded, stroked, shadow, line, image, nested clips) through `fulgurite-device`'s band renderer in bands of 1, 3, 5 and 7 rows: 0 depend on the band height and 0 are more than one level from `Canvas`; 5,000 lists under a random fractional damage region in 5-row bands against `Canvas::render_within`: 0 past one level. Image store answers, PNG widening, golden handling, contrast sampling and the backend contract read sound. The platform tree's roles, names, states and bounds match the widget tree; its action side does not (theme D). The decoders keep the caller's limit for large frames, not for many small ones. |
| Gates (gates nobody injected into) | **met for the GPU and consumer gates; partly met for the rest** | Every mechanism injection below went red by name, with the quantity printed. The renderer churn gates cannot see a small store that never evicts (R-n-gates-1), and two static meta-gates miss what lies outside their parse. |

**Gates that held under injection** (the gates reviewer's, each red by
name, each restored green):

- `consumers_marked.rs` with `shadow-oracle`: the re-hover's mark deleted
  in `driver.rs` (left `[Some(2)]` against `[Some(3)]`, the oracle's first
  divergence at frame 4, node 1, field `paint`), and the visibility
  delivery reverted in `hooks.rs` (both visibility-flip tests red). Under
  `Everything` both stayed green, as they should.
- `glass_parity.rs`: the adaptive tint removed from `shader.wgsl`; B1 read
  23,381 of 24,000 panel pixels over 8 (bound 2), and the flush-edge case
  14,400 and 18,000.
- `device_lost.rs`: the device-lost callback removed; red with "present
  Ok(true); lost now: None".
- `alloc.rs`: one `Vec::with_capacity(8)` per `Cmd::Text`; the caret frame
  read 22 against a floor of 21 (bound 0).
- `hostile_seams.rs`: the zero-size coverage guard removed (resets 10,
  give-ups 10), and the zero-size image guard removed, which only the
  atlas counters see (ink equal at 1,024 px a frame; resets 1, give-ups 10
  against 0, 0).
- K1, `check_lss_parity.sh`: a same-size, different-bytes `.rodata` change
  (`#title { font-size: 19px }`) refused on both firmwares.
- `check_toolchain_targets.sh`: each of three targets dropped alone was
  refused by name.
- `check_doc_paths.sh`: a `--bin` citation of a dependency and a
  nonexistent `--bin` both refused.
- `check_static_plants.sh`: an unplanted line in the recipe body, alone or
  chained with `&&`, refused.
- `gpu_skip.sh --selftest` (read): its positive control greps live
  `eprintln!` strings, not comments.

## 3. Themes and root causes

**A. What the agent reports is narrower than what the window does** (6:
R-n-agent-1, -2, -3, -4, -5, -6). Each answer is computed from a fixed
list that stood for a family when it was written: seven container fields
for "what the derive paints" (M63/T63.6 added three more it reads), a
node's own paint for "what changed" (the host's focus ring is nobody's
paint), a node's box for "what it inks" (a shadow inks past it), a harness
agent that is never handed a frame, one axis for "scroll into view", and
the `input.*` prefix for "what a session did". The drive harness codifies
one of them: a focus move is declared `visible: False`. The window was
right in every case; the agent under-reported it.

**B. Shaping beyond a single script and visible characters** (4:
R-n-text-2, -3, -4, -5). Itemisation is per character and per (direction,
face): a joiner or mark the primary face maps splits a cluster across
runs, a face that covers two scripts shapes the second with the first's
shaper, default-ignorable characters are drawn on every path, and once
bidi is on, CRLF is two paragraphs. The two text costs, R-n-text-1 (the
bidi reorder copies the whole text's levels per line) and R-n-text-6 (a
string flips between two advance rules), sit beside this theme rather than
in it.

**C. A swap's guarantees were built for the case the fixtures exhibit**
(5: R-n-reload-1, -2, -3, -4, -5, and R-i-platform-3, reopened in §5). A
refused swap holds carried descriptors and not boot jobs, because
chain-app's boot returns none; the watcher fires on `.rs` under `src/`,
because the fixture's WGSL is inline; the stamp hashes this repository's
sibling layout; a shader refusal goes to stderr, not the bar; a theme is
told at window open and not at a swap. Each is a sibling of a mechanism
that works where it was shown.

**D. A gate or a limit counts a narrower quantity than the one it claims
to bound** (6: R-n-gates-1, -2, -3, -4, R-n-shell-2, -4). The churn gates
bound twice the whole warm heap, not the growth per frame; the GIF limit
charges pixel bytes, not what each frame holds; the GIF feed sums
durations in `u32`; `check_static_plants.sh` reads the text under
`static:`, not the recipe `just` runs; `check_retired_claims.py` reads
whole-line `//` comments, not every comment; a plant's EXPECT matches the
check's green output. This is AGENT.md's "the bound was computed from the
wrong quantity", and in the meta-gates R7's theme A (a gate that reads a
spelling rather than what runs).

**E. Accessibility actions that do not land where they say** (2:
R-n-shell-1, -3). A row's Click is a screen-point press at its centre,
which can press a control outside the row; a disabled control still lists
the actions dispatch will refuse. Both are the platform tree announcing
an action its routing does not honour.

The remainder: R-n-text-1 and R-n-text-6 (costs and consistency of the
Complex path), R-n-core-1 (a wheel compared against the raw, not the used,
offset) and R-n-shell-5 (doc drift).

## 4. Findings by area

Each finding gives its severity after the skeptic (with the reviewer's,
where it changed), its verdict and how it was shown, then where, the
claim, the showing with its numbers, the fix shape, and the skeptic's
reading.

### Hot reload

**R-n-reload-1: A refused swap still runs the new build's boot jobs.**
S3, confirmed, shown by a probe. `crates/fulgurite-reload/src/lib.rs`
(`Reloader::swap_all`).

- **Where:** `Reloader::swap_all`, whose rustdoc says one refusal "leaves
  them all on the build they run and starts nothing (M91/T91.40)";
  `Program::host` in `crates/fulgurite-shell/src/program.rs`, which holds a
  boot's jobs until a spawner is installed; `Local::unlent` in
  `crates/fulgurite-shell/src/session.rs`, which installs the pool, and
  `Host::set_spawner`, which spawns the held jobs at once.
- **Claim:** each new build is booted in `swap_all`'s first loop, and the
  boot installs the pool, so every job the boot returns starts before
  `swap_all` knows whether a later session's boot refuses the swap.
  T91.40 deferred only carried descriptors (`start_carried`). A load, a
  write or a request runs on a refused swap, into a session nobody keeps.
  Subscriptions started by a boot presumably share the path; not probed.
- **Showing:** a probe cdylib whose boot returns one job that counts its
  runs, and a loader that boots two v1 sessions and swaps to a build where
  the second program does not exist, as `refused_swap_reissues_nothing`
  arranges. Output: swapped false, error "no window program 9"; the new
  build's boot job ran **1** time (want 0). The fixture's gate counts only
  a carried step, and chain-app's boot returns no jobs, so it cannot see
  this.
- **Fix shape:** hold the boot's jobs and subscription starts in the hot
  boot path as carried descriptors are held, and start them in
  `Session::start_carried`; give chain-app a boot job so the existing gate
  counts it. Or narrow the rustdoc to "starts no carried work".
- **Skeptic (B):** confirmed by reading the path at `a78486f0`
  (`Session::boot` to `Local::from_program` to `unlent` to
  `set_spawner`, all inside `build.boot` in the first loop, before the
  refusal); the rustdoc is wrong for boot jobs. S3: it needs a
  multi-window hot application whose later program's boot fails.

**R-n-reload-2: The watcher builds only on `.rs` changes under `src/`, so
a shader file, an `include_str!` asset, `build.rs` or `Cargo.toml` never
reaches a hot window.** S3, confirmed, shown by a probe.
`crates/fulgurite-winit/src/lib.rs` (`hot::watch`).

- **Where:** `hot::watch` watches `dir/src` only, and only events whose
  path has the extension `rs`.
- **Claim:** the book (`book/src/hot-reload.md`) says the window rebuilds
  "every time you save a source file", and T83.8's story is that a WGSL
  edit reaches the running window. It does only because
  `fixtures/hot-window` keeps its WGSL inline (`SWATCH`). In the usual
  layout, a `.wgsl` file read through `include_str!` (as `fulgurite-wgpu`
  does itself), a saved shader does nothing until a `.rs` file is touched;
  likewise an `include_bytes!` image, `build.rs`, the manifest, and a
  sibling crate the application depends on.
- **Showing:** a probe calls `hot::watch` on a temporary crate and counts
  build requests per write: `src/lib.rs` 1 (control); an
  `include_str!`'d `src/shader.wgsl` **0**; `build.rs` **0**; `Cargo.toml`
  **0**.
- **Fix shape:** trigger on any file under `src/` plus `build.rs` and
  `Cargo.toml` (cargo's fingerprint decides whether anything changed, and
  an unchanged build is already dropped by `Reloader::outcome`'s hash), or
  read cargo's dep-info for the watched set. Give the hot-window drive's
  GPU leg a `.wgsl` file.
- **Skeptic (B):** confirmed by reading the one-line filter; the code's
  own rustdoc and `docs/plan-window-reload.md` say `src/` and `.rs`, and
  the book overstates it.

**R-n-reload-3: A boot that overflows the stack kills the window and every
kept value; the limit is undocumented.** S4 (reviewer S3), confirmed, shown
by a probe. `crates/fulgurite-reload/src/lib.rs` (`Reloader::swap_all`).

- **Where:** `swap_all` boots the new build synchronously on the event
  loop's thread, under `catch_unwind`.
- **Claim:** `catch_unwind` covers a panic, not a stack overflow (an
  abort) or a boot that never returns (a frozen loop). Under hot reload
  either takes down the window and its `#[reload(keep)]` state. The plans
  and the book say only that "a refused or panicking build leaves the old
  one running".
- **Showing:** a probe build whose boot recurses with a 512 B frame; the
  loader swapping to it prints "has overflowed its stack ... aborting",
  exit status **134**. The same probe with a non-recursing boot swaps.
- **Fix shape:** name the limit beside "a panicking build leaves the old
  one running" in `docs/step4-hot-reload.md`'s "What is not recovered"
  list (which names `panic = "abort"` and a double panic). Booting on a
  helper thread with a large stack and a deadline may be barred by the
  `Rc` in `Program`.
- **Skeptic (B):** real, but not specific to boots or swaps: infinite
  recursion in any handler kills a non-hot window the same way, and an
  overflow is not a panic, so no stated contract is broken. What remains
  is a doc gap; lowered to S4.

**R-n-reload-4: Outside this repository's directory layout, the ABI
stamp's source hashes collapse to one constant and its lock hash to
`none`.** S4 (reviewer S3), confirmed, shown by a probe.
`crates/fulgurite-reload/build.rs`.

- **Where:** `build.rs` hashes `crates/fulgurite`, `crates/fulgurite-shell`
  and `crates/fulgurite-reload` as siblings by those exact names, and
  reads `crates/../Cargo.lock`.
- **Claim:** from a registry the directories are named with their version,
  so the file walk finds nothing, each source field hashes only the string
  `Cargo.toml`, and all three read the same constant whatever the sources
  hold. The lock field reads `none`, so accesskit's locked version, which
  the stamp's rustdoc relies on, is not compared. Nothing warns. M49/T49.1's
  "any edit to those crates refuses every later library" stops holding;
  the version field still catches a version bump.
- **Showing:** `build.rs` compiled alone and run against a registry-shaped
  copy: `FULGURITE_SRC_CORE`, `FULGURITE_SRC_SHELL` and
  `FULGURITE_SRC_RELOAD` all read `d33862ee25aae9a5`, and
  `FULGURITE_SRC_LOCK` reads `none`; inserting a first variant into the
  copy's `Cmd` left the output **identical**. The control, a
  workspace-shaped copy, moves the core hash on a one-line edit.
- **Fix shape:** at least a `cargo:warning` or a refusal when a hashed
  crate's `src/` is missing; better, locate the crates through cargo (each
  crate's own build script exporting its hash). A git dependency keeps
  the layout but hashes fulgurite's own `Cargo.lock`, not the consumer's.
- **Skeptic (B):** the exposure is a registry install, and publishing is
  out of scope (M92's D10, `docs/plan-goal-fixes-d06e7bec.md`). The
  comment in `build.rs` admits the lock half. Lowered to S4.

**R-n-reload-5: A WGSL error in a hot-swapped build is reported nowhere in
the window.** S3, confirmed by reading (not run).
`crates/fulgurite-winit/src/lib.rs` (`swap_step`).

- **Where:** `swap_step` discards `set_shaders`' refused count (`let
  _refused = ...`), as does the window's first install; `Gpu::set_shaders`
  in `crates/fulgurite-wgpu/src/custom.rs` reports a refusal on stderr
  only.
- **Claim:** a WGSL edit is a string inside Rust, so the build succeeds and
  the swap goes ahead; the GPU refuses the module, prints one line and
  draws the fallback. The reload bar, built to say "your edit did not
  take", shows nothing, and `app.reloads` carries no count. X6 in
  `docs/plan-gpu-extension.md` rejected M36's panic screen for this case,
  not the reload bar. A shader typo looks like a shader that draws grey.
- **Showing (not run):** `just hot-window-drive --gpu` with the copy's
  `SWATCH` edited to invalid WGSL; an assertion that the bar is up after
  the swap fails, and `app.reloads.error` is null.
- **Fix shape:** when `set_shaders` answers a count above 0 after a swap,
  put the refused names into the bar (`Reloader::warning` or a shader
  line), report the count in `app.reloads`, and add the injection to the
  GPU leg.
- **Skeptic (B):** confirmed by reading; nothing reaches the reloader's
  error or warning, the bar or `app.reloads`. Stderr is visible when the
  window was started from a terminal, which keeps it at S3. The GPU leg
  was not run.

### Agent

**R-n-agent-1: The journal signs a container from seven fields, so a
container's shadow colour or offset, and anything a hand-written container
paints itself, changes on screen with no change and no damage reported.**
S2, confirmed, shown by a probe. `crates/fulgurite-agent/src/journal.rs`
(`measure_into`).

- **Where:** the container branch of `measure_into` hashes `radius`,
  `shadow`, `bg`, `border_color`, `border_width`, the fade and `fill`. The
  derive's container paint calls `ops::shadow`, which also reads
  `shadow_color`, `shadow_offset` and `disabled` (M63/T63.6, M97/T97.6);
  none of the three is hashed. A hand-written container that paints more
  (`ScrollView`'s track and thumb) is signed the same way unless it owns a
  visible part (M48/T48.4).
- **Claim:** `ui.lastChange` and `ui.lastDamage` say nothing changed on
  frames whose display list changed. The journal's comment that a
  container "signs exactly what the derive's paint draws before it
  recurses" is false since T63.6, and never held for hand-written
  containers.
- **Showing:** a page holding a panel with `shadow(8)`: a rule changing
  only its `shadow_color` gives a changed paint hash, 0 changes, 0 damage
  regions; only `shadow_offset` (0,2 to 12,12), the same; a background
  change on the same node (control), 1 change, 1 region. A 100 px
  `ScrollView` of four 60 px buttons, one wheel of 40: the thumb moved from
  y 0..42 to 17..58 at x 192..200, and `ui.lastDamage` was one region
  `[0,0,150,100]`, which does not cover it.
- **Fix shape:** sign a container by painting its own prologue into a list
  as the leaf branch does, or hash every field the container paint reads,
  held by a gate that enumerates them; sign a hand-written container's own
  paint with its children elided. Plant: drop `shadow_color` from the hash.
- **Skeptic (A):** re-ran both probes and got the same figures. The probe
  counts five misses, but four are rows below the viewport and clipped;
  the thumb is the real one. Confirmed, S2.

**R-n-agent-2: The host draws the focus ring outside every node's paint,
so a Tab that moves it reports no change and no damage.** S2, confirmed,
shown by a probe. `crates/fulgurite/src/driver.rs` (`paint_focus_ring`).

- **Where:** `paint_focus_ring` draws one ring after the tree, outset past
  the focused box (`ops::focus_ring`); the journal signs each leaf by its
  own paint only.
- **Claim:** keyboard focus moving is a visible change the agent does not
  report, so any drive that asserts or bounds damage on a focus move (D3's
  keyboard pass, a widget drive's focus action) reads "nothing happened".
- **Showing:** two buttons in a column, Tab, Tab: the host's list changed,
  the ring moved from `[-4,-4,64,38]` round the first to `[-4,50,56,92]`
  round the second, and `ui.lastChange` and `ui.lastDamage` were both
  empty.
- **Fix shape:** the journal records the ring as a pseudo-node (the focused
  index and the ring's rect, damaging old and new when either moves or
  focus-visible flips). Gate: the probe both ways (a Tab with a zero ring
  width reports nothing).
- **Skeptic (A):** re-ran it with the same result. Nothing in the journal
  mentions the ring, and `scripts/drive/harness.py` declares "a focus move"
  not visible, so the blind spot is codified rather than caught.

**R-n-agent-3: Journal damage is the node's box, not what it inks, so a
shadow is reported smaller than the window repaints.** S3, confirmed,
shown by a probe. `crates/fulgurite-agent/src/journal.rs` (`Geom::ink`).

- **Where:** `Geom::ink` is the box intersected with the clip; retention
  uses the shadow's ink for a `Cmd::Shadow`.
- **Claim:** the damage regions' doc says what an agent sees is what a
  frame would redraw; for a node whose paint inks past its box it is not.
  The focus ring (R-n-agent-2) is the same shape.
- **Showing:** a panel box `[0,0,800,16]`, shadow spread 4 to 16 at offset
  (0,12): the new shadow inks `[-16,-4,816,44]` (39,936 px²), and
  `ui.lastDamage` is `[[0,0,800,16]]` (12,800 px², 32% of it).
- **Fix shape:** damage a node by the union of its commands' ink, clipped
  as now; the journal already paints leaves into a list.
- **Skeptic (A):** re-ran it with the same figures; the ink outside the
  box is where the window does repaint. S3.

**R-n-agent-4: `TestApp`'s failure trace answers `ui.lint`,
`ui.lastChange` and `ui.lastDamage` from an agent never handed a frame.**
S3 (reviewer S2), confirmed, shown by a probe.
`crates/fulgurite-agent/src/harness.rs`.

- **Where:** `TestApp::new` builds a private agent and nothing calls
  `frame_done` on it; `trace.rs` collects from it. The trace module excuses
  only `app.perf`.
- **Claim:** M91/R-l-15 made a failure write these three answers to the
  trace as what the frame knew; each is empty at frame 0, so a per-frame
  audit code (W1001–W1009, W1013, W1014) never appears, and the trace's
  lint line can never print one. `tests/harness.rs` checks only that the
  lines are present.
- **Showing:** the harness's own host plus an unwired button: an agent
  handed one frame reports `["W1014"]`; the `TestApp` failure trace on the
  same tree reports no findings at frame 0, and empty changes and damage.
- **Fix shape:** `TestApp` hands its agent each frame (through a hook on
  `AgentHost`), or leaves the three answers out of the trace rather than
  writing empty ones. Gate: a W1014 present in the trace.
- **Skeptic (A):** re-ran it. One correction: `ui.lint` is not a constant,
  since sheet findings (W1010, W1012) are appended without a frame, so
  only the per-frame audit codes are lost. It is a diagnostic on a failure
  path and no gate depends on it; lowered to S3.

**R-n-agent-5: `input.scrollIntoView` reads only the vertical axis, so a
control in a horizontal `ScrollView` is never revealed.** S3, confirmed,
shown by a probe. `crates/fulgurite-agent/src/lib.rs` (`scroll_step`).

- **Where:** `scroll_step` compares the vertical position and height only
  and emits a vertical step only; the ancestor walk accepts only the
  `scrollview` kind.
- **Claim:** the method's doc makes it the prerequisite for reaching a
  scrolled-away control, and `input.fill`'s refusal points at it; for a
  horizontal scroller it does nothing and answers unreachable.
- **Showing:** a horizontal `ScrollView` 200 px wide of four 150 px
  buttons; the fourth at `[450,0,600,40]`: `input.scrollIntoView` answers
  0 steps, reachable false, bounds unchanged. Control: one plain wheel of
  -400 over the scroller moves it to `[50,0,200,40]`.
- **Fix shape:** compare on both axes and send the step the scroller reads;
  ask the node for its axis rather than matching the kind name, so a
  `Repeat` or another scroller is covered.
- **Skeptic (A):** re-ran it with the same answers. S3.

**R-n-agent-6: A session recording keeps only `input.*`, so
`app.setPalette` and `app.retry` are dropped from the script, and the
header has no palette.** S4 (reviewer S3), confirmed by reading.
`crates/fulgurite-agent/src/session.rs` (`Recording`).

- **Where:** the recording's note step keeps a method only when its name
  starts with `input.`; the header holds the viewport, stylesheet,
  measurer and start frame.
- **Claim:** a session that switched to the dark palette before its clicks
  replays under the host's default; the module doc says a replay against
  a mismatched state is a hard error.
- **Showing (not run):** record `app.setPalette` to dark, then a click; the
  recording holds 1 entry, and a replay on a fresh host succeeds with the
  light palette.
- **Fix shape:** record every method the dispatcher routes to the host, or
  refuse to record a session with a non-input state change; put the
  palette in the header.
- **Skeptic (A):** confirmed by reading; the filter is unconditional.
  Lowered to S4: no code outside two test files constructs a recording, so
  no endpoint records a live session, and a palette changes colours, which
  a geometry replay does not read ("possibly the layout" is unsupported).

### Text

**R-n-text-1: Every line of bidi text copies the levels of the whole
text, so wrapped or multi-paragraph text with any RTL character is
quadratic.** S3 (reviewer S2), confirmed, shown by a probe.
`crates/fulgurite-text/src/lib.rs` (`place_line`).

- **Where:** `place_line` calls the bidi crate's `visual_runs` once per
  line, and unicode-bidi 0.3.18's reorder clones the level array of the
  whole text, one level per byte across all paragraphs, on every call.
- **Claim:** once any character in the text has an RTL class, shaping costs
  lines times text bytes. A `TextArea` reshapes the whole document on a
  length change, so a Hebrew or Arabic document, or a Latin one with one
  Hebrew word, pays it per keystroke. Distinct from R-m-widgets-text-2
  (T98.25, the per-run unit scans), whose fix leaves this standing.
- **Showing:** `ComplexText` over the pinned DejaVu, a line of Latin
  repeated, plus one Hebrew letter, at 16, 32, 64, 128 and 256 KB: 2.26,
  5.21, 12.20, 31.27, 90.48 ms (x2.89 at the last doubling), against the
  same text without it at 1.75, 3.49, 7.06, 14.20, 29.50 ms (x2.08).
  Hebrew paragraphs reach 113.5 ms at 352 KB. The bidi call alone takes
  11.1, 13.95 and 54.6 ms at 64, 128 and 256 KB, against about 3 ms to
  build the bidi info. A count gate: levels copied per shape, bounded
  linear in the text.
- **Fix shape:** reorder each line from its own slice of the levels,
  copied into a scratch buffer the shaper keeps, with the bidi crate's
  static reorder over a slice.
- **Skeptic (B):** re-ran both probes (the figures above are the
  skeptic's). Lowered to S3: below 32 KB the excess is under 2 ms, and its
  sibling R-m-widgets-text-2 was rated S3.

**R-n-text-2: Per-character face choice splits a cluster across shaping
runs: ZWJ conjuncts, the eyelash ra and Arabic ZWJ joining are lost, and
the caret stops inside the cluster.** S2, confirmed, shown by a probe.
`crates/fulgurite-text/src/lib.rs` (`shape_paragraph`).

- **Where:** `shape_paragraph` starts a new run whenever the face changes,
  fed by `FontStack::face_for` in `crates/fulgurite-shell/src/text.rs`,
  which picks a face per character: the primary for anything it maps,
  ZWJ and ZWNJ included. Basic's prepare step follows the same rule.
- **Claim:** on the stock stack (Noto Sans primary, which maps the
  joiners; scripts from fallbacks) a joiner inside a Devanagari or Arabic
  word goes to the primary and splits the word into two shaper runs, so
  the shaper never sees the sequence. Each run boundary becomes a caret
  stop, so the caret and the breaker's mid-word fallback can stop between
  a virama and its joiner. Marks the primary lacks but a later fallback has
  split the same way.
- **Showing:** system stack, Complex, 32 px. र्‍य (ra, virama, ZWJ, ya):
  faces 5, 5, 0, 5; glyphs `[52, 81, 51]` (ra, a visible virama, ya)
  against one face's `[209, 51]` (the eyelash ra); carets at 0, 6, 9, 12.
  क्‍ष: `[25, 81, 59]` against `[183, 3, 59]` (the half ka). Lam with ZWJ:
  `[1389]` against DejaVu alone `[3, 5337]` (the initial form). A, then
  U+20DD from face 9: carets at 0, 1, 4.
- **Fix shape:** choose a face per grapheme cluster: a joiner, variation
  selector or combining mark takes its base's face when that face maps it;
  the same rule in Basic's prepare step. Gate: each string's glyphs equal
  its script face's alone, and no caret falls inside a grapheme.
- **Skeptic (B):** re-ran it with the same figures; no earlier review
  records per-character itemisation. S2: wrong glyphs for real orthography
  (Marathi's eyelash ra, explicit half forms) on the stock stack.

**R-n-text-3: Runs split on direction and face only, with the script
guessed from the first character, so a face covering two scripts shapes
the second with the first's shaper.** S3 (reviewer S2), confirmed, shown
by a probe. `crates/fulgurite-text/src/lib.rs` (`shape_paragraph`).

- **Where:** runs split on direction and face, then the buffer's script is
  guessed from the run and the shaping plan keyed on it.
- **Claim:** a run holding Latin then Devanagari in one face, or Hebrew
  then Arabic in DejaVu (the `bundled-font` stack), is shaped as the first
  script: Devanagari is not reordered or conjoined, Arabic not joined.
  `ComplexText`, a one-face measurer, has it on every mixed line.
- **Showing:** `ComplexText`, Noto Sans Devanagari: किस्त gives
  `[607, 25, 215, 40]` (the i-matra reordered, the conjunct); "Hi किस्त"
  gives `[25, 67, 60, 81, 40]` for the Devanagari (matra after ka, a bare
  virama). DejaVu: سلام gives `[1390, 5366, 5293]` (joined, lam-alef);
  "ש سلام" gives isolated forms.
- **Fix shape:** itemise by script too (Common and Inherited resolved to
  the neighbouring run) and set each buffer's script rather than guessing.
- **Skeptic (B):** re-ran it, and added a probe on the system stack:
  "שלום سلام" shapes the Arabic correctly, because the space goes to the
  primary face and splits the run, and "Hi किस्त" is correct, because the
  two scripts sit in different faces. It bites only with one face covering
  two scripts: a Mukta- or Hind-style primary, the bundled DejaVu stack,
  or a one-face `ComplexText`. Lowered to S3.

**R-n-text-4: Default-ignorable characters are drawn: a `?` where no face
maps them, the face's own glyph, or a wide advance on the fontdue path.**
S2, confirmed, shown by a probe. `crates/fulgurite-shell/src/text.rs`.

- **Where:** the prepare step, `face_for` and `substitute`, and
  `needs_shaping`.
- **Claim:** no path treats a default-ignorable code point as invisible.
  A selector no face maps becomes the substitute `?` in both modes (a kanji
  with an ideographic variation selector, every tag character of a
  subdivision flag). Under Basic, the default mode, fontdue draws what the
  face has: Noto Sans inks LRM, RLM, LRE to RLO and CGJ; DejaVu inks LRI to
  PDI. Under Complex, a run the shaper declines still goes to fontdue: SHY
  draws a hyphen mid-word and U+2060–U+2064 take 20 px each, although
  `needs_shaping`'s doc says its list excludes the zero-width, joiner and
  bidi controls (its range includes U+2060–U+2064).
- **Showing:** "a", a character, "b" at 32 px against "ab" (38 px): system
  Basic inks U+00AD (+11 px), U+034F, U+200E, U+200F and U+202A–U+202E (RLM
  is an 8x28 px glyph) and widens U+2060–U+2064 by 20 px; system Complex
  still has U+00AD and U+2060–U+2064; DejaVu Basic inks U+2066–U+2069
  (+17 px). With a word joiner the same string measures 38 px through the
  shaper and 58 px through the stack under Complex; with SHY, 38 and 49.
  A kanji with U+E0100 draws a 14 px `?` in both modes; the England flag
  draws seven.
- **Fix shape:** map default-ignorables (and SHY not at a break) to no
  glyph and no advance in the prepare step, `face_for` and the fontdue
  layout, and drop them from the no-shaping set. Gate: each listed
  character between "a" and "b" places exactly the glyphs and width of
  "ab", under both modes and both stacks.
- **Skeptic (B):** re-ran it with the same figures. S2: not known before,
  and an RLM drawn as a visible box under the default mode is ordinary in
  mixed-direction strings.

**R-n-text-5: With any RTL character, CRLF is two paragraphs: each CRLF
paints an extra empty line, and Basic disagrees.** S3, confirmed, shown by
a probe. `crates/fulgurite-text/src/lib.rs`.

- **Where:** paragraphs are taken from the bidi info, which splits after
  CR and after LF; `break_and_place` gives an empty paragraph a line.
- **Claim:** without bidi, "abc", CRLF, "def" is one break; once an RTL
  character builds the bidi info it is three lines. Paste normalises CRLF,
  but a label, `TextArea::set_str`, Markdown or any program-set string with
  Windows line endings and one RTL character is drawn double-spaced under
  Complex, with the caret a line lower than under Basic.
- **Showing:** pinned DejaVu, 16 px, Complex: "אbc", LF, "def" is 38 px
  tall with "d" on line 1; with CRLF, **57 px** and line **2**. Complex
  without RTL and Basic with it: 38 px, line 1.
  `crates/fulgurite-shell/tests/line_ends.rs` says CRLF "must break once,
  on every measurer" but tests only a left-to-right string.
- **Fix shape:** merge a paragraph that is exactly the LF of a CRLF into
  the one before it; add the CRLF-with-RTL case to `line_ends.rs`.
- **Skeptic (B):** re-ran it with the same figures. Not R-m-widgets-text-1,
  whose T98.6 checked CRLF without bidi. S3.

**R-n-text-6: Under Complex one typed character moves every glyph before
it by up to 22 px, because the whole string flips between two advance
rules.** S3, confirmed, shown by a probe.
`crates/fulgurite-shell/src/text.rs` (`complex`).

- **Where:** whether a string is shaped is decided per string from
  `needs_shaping`; fontdue's pen ceils each advance and the shaper's does
  not.
- **Claim:** typing an emoji, a combining accent, CJK punctuation or a
  Hebrew letter at the end of a Latin field contracts every earlier word by
  about half a pixel a glyph, and Backspace expands it again. R-shell-text-2
  (T91.28) handled the `TextArea` consequence; a `TextInput` or a label
  still jumps. Measure and paint agree, so no gate sees it.
- **Showing:** system stack, 16 px, "The quick brown fox jumps over the
  lazy dog" plus one of a space and א, a space and an emoji, U+0301 or 。:
  40–41 of 44 earlier carets move, by at most 21.96–22.12 px; the caret
  before "dog" goes from 327.0 to 305.52.
- **Fix shape:** make the two rules agree on Latin (fractional pens on the
  fontdue path, or ceiled ones on the shaper's), or decide the mode per
  widget; at least record the jump as a cost of Complex in
  `docs/results-text.md`.
- **Skeptic (B):** re-ran it with the same figures. It follows from K81a's
  per-string decision (`docs/results-text.md`, M81/T81.3), and no doc
  records the visible jump. S3: Complex is opt-in.

### Core frame internals

**R-n-core-1: After a list shrinks, a `Repeat` swallows the first wheel
although it has nothing to scroll.** S4, confirmed by the coordinator's
reading (the reviewer's probe, not re-run). `crates/fulgurite/src/repeat.rs`
(`Repeat::on_event`, the scroll arm, lines 1124–1130).

- **Where:** the raw scroll offset is kept past the end on purpose and
  clamped where it is used (M27/T27.10). The wheel arm compares the clamped
  target with the **raw** offset, not with the offset in use.
- **Claim:** after the row count shrinks below what fits, the first wheel
  in either direction answers consumed, writes 0 and moves nothing. The
  arm's own rule is that it declines at an end so the parent gets the rest
  of the gesture, so an enclosing `ScrollView` or the page loses that
  gesture.
- **Showing:** a `Repeat` of 50 labels at 20 px in a 100 px host, wheeled
  to the end (raw 900); the count set to 3: raw stays 900, the maximum is
  0. One wheel of 10: `pump()` answers handled **true** and raw becomes 0,
  with nothing moved; a second, identical wheel answers false. With the
  fix the first must answer false.
- **Fix shape:** compare against the offset in use, and write the target.
  Check the key arm (which already uses the used offset) and the reveal
  path for the same mix.
- **Skeptic (coordinator):** at `a78486f0` the arm compares the target
  (clamped to a maximum of 0) with the raw 900, so they differ and the
  wheel answers handled while the painted offset, clamped to 0, does not
  move. S4.

### Shell and platform

**R-n-shell-1: A screen reader's Click on a list row presses whatever
control lies under the row's centre.** S2, confirmed, shown by a probe.
`crates/fulgurite-shell/src/session.rs` (`Local::click_for_platform`).

- **Where:** reached from `Session::a11y_action` for every id inside an
  arena (`List`, `Repeat` and `Dyn` rows), and from the window's action
  handler.
- **Claim:** a row's control is clicked by posting a press and release at
  its bounds' centre, with no check that the centre lies inside the
  scroller's clip, that the node is hidden, or that nothing covers it. For
  a row half out of a `ScrollView` the press lands on the control below
  the scroller; for a row wholly out of view it is routed and answers true
  but presses nothing or something else. Since M92/T92.96 a row's button
  advertises only Click because this route reaches the row's handler; that
  holds only for a visible, uncovered centre.
- **Showing:** a column of an 80 px `ScrollView` holding ten 34 px row
  buttons, then a "Delete everything" button, read through
  `Session::a11y_tree`. Row 2 (y 68..102, not hidden): routed, pressed
  "Delete everything" **once** and the row 0 times. Row 3 (hidden): routed,
  pressed nothing.
- **Fix shape:** route a row's action to the row's own control through the
  arena owner, as the main table does; at least refuse a hidden node or a
  centre outside the clip chain, and reveal first (T95.8). Add the
  half-visible row and a covering control to
  `crates/fulgurite-winit/tests/a11y_tree.rs`.
- **Skeptic (A):** re-ran it with the same result. The only earlier mention
  (M97/T97.7) is about menu and tree items advertising no Click, not this.
  S2.

**R-n-shell-2: The GIF decoder's limit does not bound what a GIF of many
small frames holds.** S3 (reviewer S2), confirmed, shown by a probe.
`crates/fulgurite-shell/src/image.rs` (`decode_gif`).

- **Where:** the held-bytes figure charges pixel bytes only.
- **Claim:** each frame also costs a vector header, its delay entry and an
  allocator chunk far larger than a tiny frame's pixels, none of them
  charged. `docs/results-images.md` (M92/T92.71) says the bytes held are
  bounded by the limit the application passes.
- **Showing:** a 1x1 GIF at 23 B a frame, limit 16 MiB: 1,000,000 frames
  peak at 33,397,386 requested bytes (1.99x the limit); 4,000,000 frames
  (exactly at the limit's pixel count) grow the process's high-water mark
  by 239,964,160 B (**14.3x**), and decode answers Ok.
- **Fix shape:** charge each frame its bookkeeping, or cap the frame count
  and answer too large; add a many-tiny-frames case to
  `crates/fulgurite-shell/tests/image_decode.rs`.
- **Skeptic (A):** re-ran both with the same figures. Lowered to S3: the
  memory is about 2.6x the file's own bytes (a 92 MB file for 240 MB), not
  the few-bytes-to-gigabytes amplification T91.5 fixed, so a hostile sender
  must ship the bulk.

**R-n-shell-3: A disabled control still advertises Click (and Increment
and SetValue) to the platform.** S3, confirmed, shown by a probe.
`crates/fulgurite/src/observe.rs`.

- **Where:** the node is marked disabled and then its widget's `observe`
  adds its actions whatever the state; `inherit_disabled` removes only
  Focus.
- **Claim:** M92/T92.99's rule is that a node announces no action it would
  then ignore. Dispatch refuses a default action on a disabled node
  (M91/R-core-event-3), but the node still lists Click, so a screen reader
  offers "press" on a disabled Submit. R-l-2 named this and its fix removed
  only Focus.
- **Showing:** a button with a handler, disabled by a rule: enabled,
  disabled false, Click advertised, the action handled, 1 press; disabled,
  disabled true, **Click advertised**, not handled, 0 presses.
- **Fix shape:** after `observe`, clear every action but scrolling on a
  disabled node and its inherited descendants; extend `tests/disabled.rs`
  to the whole action set.
- **Skeptic (A):** re-ran it. AccessKit's clickability check does not
  filter disabled nodes, so the platform sees it. The impact is a press
  that does nothing: S3.

**R-n-shell-4: `GifFeed` sums delays in `u32`, so a long GIF panics on
open in debug and seeks to the wrong frame in release.** S4 (reviewer S3),
confirmed, shown by a probe. `crates/fulgurite-shell/src/video.rs`.

- **Where:** the feed's open step sums all delays into a `u32` duration,
  and its frame step sums a prefix the same way.
- **Claim:** a GIF delay reaches 655,350 ms, so 6,554 such frames overflow;
  a file of 6,600 1x1 frames is about 152 KB.
- **Showing:** a library answering 6,600 frames of 655,350 ms (true length
  4,325,310,000 ms): debug panics with "attempt to add with overflow" in
  open; release seeks 100,000,000 ms to frame 13 at 8,971,888 ms with a
  duration of 30,342,704, where frame 152 was expected.
- **Fix shape:** sum in `u64` and saturate the published duration and
  position, or refuse such a source in open.
- **Skeptic (A):** re-ran it in debug. Lowered to S4: the trigger is a GIF
  longer than 49.7 days, the panic is debug-only and in a worker, and
  release only mis-seeks such a file.

**R-n-shell-5: `dialog.rs`'s rustdoc promises colour and font pickers that
do not exist.** S4, confirmed in part, by reading.
`crates/fulgurite-winit/src/dialog.rs`.

- **Where:** the module doc's first line.
- **Claim:** it opens "Platform file, colour and font pickers"; `Dialogs`
  has only `open_file`, `save_file` and `pick_folder`.
- **Showing:** the module's public functions are those three; nothing for
  colour or font.
- **Fix shape:** say "file and folder pickers".
- **Skeptic (A):** this half stands. The reviewer's second half (crate
  counts stated with no citation) is refuted: the first line cites
  `docs/plan-capabilities.md` T15.11, which records the same figures, and
  `docs/results-desktop-integration.md` repeats them.

### Gates

**R-n-gates-1: The churn gates pass a store that never evicts when its
entries are small.** S2, confirmed, shown by injection.
`crates/fulgurite-wgpu/tests/churn.rs`, `crates/fulgurite-shell/tests/churn.rs`.

- **Where:** both gates bound the heap after the churn frames at twice the
  warm heap (GPU: 8,192 warm frames, 20,000 more; canvas: 500 warm, 10,000
  more).
- **Claim:** both module docs say a store that never evicts grows with the
  frames and fails the gate; the canvas test's comment says it subtracts a
  base so a store growing a few bytes a frame can exceed the bound. The
  bound is twice the **whole** warm heap, dominated by the renderer's
  capped stores (3.58 MB on the GPU, 2.70 MB on the canvas), so a linear
  leak goes red only above about 300 B a frame on the GPU and 284 B on the
  canvas. The wrong-quantity shape; M98/T98.16 plans to show a glass-fed
  store going red in this gate.
- **Showing:** (a) a never-evicted map entry per distinct text run on the
  GPU renderer: 4,770,816 B warm, 5,885,972 B after (1.234x, bound 2x),
  ok, all of the +2.4 MB the leak. (b) The same map on the face painter
  both renderers keep: canvas 2,771,910 to 3,895,238 B (1.405x), ok; GPU
  1.222x, ok. Baselines 1.001x (canvas), 0.966x (GPU heap). The gate's own
  recorded injection was the largest store there is.
- **Fix shape:** bound the growth per frame (the difference over the frame
  count, a few bytes a frame), or the slope across two churn windows of
  different lengths, printed beside its bound; show it red with a 64 B
  entry a frame. T98.16's glass plant should use a small entry.
- **Skeptic (A):** re-ran the canvas leg with a per-frame leak in a copy:
  0 B 1.001x ok; 64 B a frame +642,048 B, 1.235x ok; 280 B a frame
  +2,802,048 B, 1.988x ok; 320 B a frame 2.121x, failed. So a store
  leaking below about 284 B a frame passes. The GPU leg was not re-run; its
  arithmetic has the same shape. S2.

**R-n-gates-2: `check_static_plants.sh` does not read a check that
`static` runs through a recipe dependency.** S3, confirmed, shown by
injection. `scripts/check_static_plants.sh`.

- **Where:** it reads the lines under `static:` in the justfile.
- **Claim:** every check in `just static` has a planted self-test, and a
  check added without one is named. A check run by a dependency of the
  recipe is not read.
- **Showing:** `static:` given a dependency that runs an unplanted check:
  `just --dry-run static` lists it first, and the gate prints "58 checks
  ... 0 with neither", exit 0. The control, the same check chained on a
  body line, is refused by name.
- **Fix shape:** read the expanded recipe (`just --dump` following
  dependencies), and add a plant whose unplanted check sits in a
  dependency. T98.7 adds `scans:` beside `static:` with the same parse, so
  it inherits the hole.
- **Skeptic (A):** reproduced in a copy. Latent: `static:` has no
  dependencies at `a78486f0`.

**R-n-gates-3: `check_retired_claims.py` reads only whole-line `//`
comments, not every comment.** S3, confirmed, shown by injection.
`scripts/check_retired_claims.py`.

- **Where:** its comment pattern matches a line starting with `//`.
- **Claim:** each retired phrase is "searched in every comment block of
  every Rust source"; the docstring admits gaps in spelling, not in comment
  form.
- **Showing:** a retired phrase spelled exactly as listed, appended to
  `crates/fulgurite/src/hatch.rs` as a trailing `//` comment, a `/* */`
  block and a `#[doc = ...]` attribute: each run reports 0 claims, exit 0.
  The `///` control is refused by name.
- **Fix shape:** read comment tokens (trailing, block and doc-attribute
  strings), with one plant per form, unless the scan moves onto T98.7's
  index, which the plan does not name for it.
- **Skeptic (A):** reproduced under a git index (the script lists files
  with `git ls-files`): trailing rc 0, block rc 0, doc attribute rc 0,
  `///` rc 1.

**R-n-gates-4: The `locks-stale` plant's EXPECT cannot tell which
workspace went stale.** S4, confirmed, shown by a probe.
`scripts/selftest/plants/static/locks-stale.sh`.

- **Where:** EXPECT is `benches-competitive`.
- **Claim:** it matches the green output (`lock ok: benches-competitive`)
  and any stale workspace under that path. The planted red today is the
  right one. It was the only static plant whose EXPECT matched its check's
  unplanted green output.
- **Fix shape:** match the stale line for that workspace's own lock file.
- **Skeptic (A):** confirmed. The plant also needs the run red, so it
  bites only when the check fails for another reason: a nit, S4.

## 5. Reopened

**R-i-platform-3: A hot swap re-tells the new session its scale, size and
insets, but not the desktop theme or the held modifiers.** S3, reopened
under its own id (`docs/results-review-7536906f.md`).

- **Why it closed.** M95 recorded it NOT REPRODUCED (T95.20) only because
  CI's display is X11, where winit reports no theme. The original showing
  proposed exactly a headless test beside the swap-without-a-face test.
- **The code is unchanged** at `a78486f0`: `swap_step`'s adopt step sets
  the waker, scale, size and insets only; the theme event is posted only
  when a window opens; a session's save carries no theme.
- **The showing it asked for, now red.** A probe program with `on_theme`
  and a palette-driven page, storing the theme in a `#[reload(fresh)]`
  field (as the book recommends for a theme constant): the page reads
  (255,255,255) at boot, **(15,18,26)** after a dark theme event, and
  **(255,255,255)** again after a swap whose adopt step mirrors
  `swap_step`'s. On any platform that reports a theme, the first automatic
  swap after launch turns a dark-desktop window light.
- **The held-modifiers half remains unshown.**
- **Ledger.** Its row in `docs/plan-review-fixes-7536906f.md`'s appendix
  reads `not-reproduced`; it is open again, with this headless showing as
  its red, and its fix belongs to the plan for this round.

## 6. Not read, still

- **Hot reload:** `fixtures/hot-host` and `hot-app` beyond their scripts;
  `fixtures/stamp-host`, `stamp-lib` and `scripts/abi_stamp.sh` (not run);
  `shim_tests.rs`; the `windows`, `everything`, `gpu`, `daemon` and `lss`
  legs of the hot-window drive (only `hot` was driven); `Reloader::open`
  for windows opened after a swap; subscriptions across a refused swap
  (inferred, not probed); held modifiers across a swap; the panic screen
  during a swap.
- **Agent:** `transport.rs` and `png.rs`; `lib.rs`'s selector parser,
  `explain`, `probe`, `get_tree` and the AccessKit snapshot; `harness.rs`
  past `fail` and `click`; the shell's shadow oracle in `hooks.rs`; the
  bodies behind the agent's paste and compose entries; the journal's row
  signing against a scrolled `Repeat` (read, not probed). No live window.
- **Text:** `crates/fulgurite-widgets/src/caret.rs` and the widgets' hit
  testing past what clusters feed them; `text.rs`'s font loading, coverage
  cache and sources, the `vector-text` outline path and subpixel phases;
  `tests/bidi_caret.rs` and `tests/paint_shaped.rs` (not run or injected);
  nothing at a scale other than 1 or with a collection-file fallback.
- **Core:** `Repeat`'s paint past the clip, `observe` and handler; `List`'s
  layout and place bodies; `display.rs` past `Scaled` (GPU banding, the
  glass-source rule; no glass was on screen); a live `.lss` file through
  `Program::live_lss` (its end, `apply_sheet`, was exercised through
  `set_stylesheet`; live `@media` and `@fills` are recorded open in M64b);
  nested arenas; a `Dyn::replace` or an `Either` switch inside a split
  application under `Boundaries`; fractional scales below 1.
- **Shell and platform:** the video job under a real stop-and-seek race
  (read only); `svg.rs` past its escaping and clip paths (it is an export
  renderer; the shell decodes no SVG); `fulgurite-wgpu` behind the shell's
  GPU backend; the accessibility adapter on a real AT-SPI bus (no screen
  reader run); live file dialogs; Android and Wayland accessibility.
- **Gates:** not run: `own_device.rs` (its GL case needs Mesa EGL), `just
  firmware-delta`, `profile-sizes` and `compare-embedded-smoke` (read). The
  build, slow and live plant tiers were not run; the static tier was
  checked by the green-output EXPECT scan and by hand. The renderer-seam
  and `ci_verify` self-tests were not injected.
- **R7's seams 3 and 5** (event variants the matrix does not cross; touch,
  long press and overlays) were outside this round; M98a's matrix covers
  part of seam 3.

## 7. What it means for M98

- **None of these is an `R-m-close` member.** The plan says so
  (`docs/plan-review-fixes-f0cbf519.md` §3): the round's findings are a
  new review's, and Q9's cap on new `R-m-close` members does not count
  them.
- **M98 may not close its last group until this round is recorded.** This
  doc is that record; the condition in §3's table ("its own results doc,
  before M98's last close") is met by it, not by its fixes.
- **The fixes need their own plan**, written from §3's themes, with
  R-i-platform-3 (§5) in it.
- **Four findings touch tasks M98 already has:**
  - **R-n-gates-1 and T98.16.** T98.16 plans to show a glass-fed store
    that never evicts going red in the churn gates; with a small entry
    those gates cannot. T98.16's plant should be a small entry, or the
    gate's bound should become per frame first.
  - **R-n-gates-2 and T98.7.** T98.7 changes `check_static_plants.sh` to
    read `scans:` beside `static:`, with the same parse; the dependency
    hole travels with it unless the change reads the expanded recipes.
  - **R-n-text-1 beside T98.25.** T98.25 makes `place_line` linear in a
    line's runs (R-m-widgets-text-2); the whole-text level copy per line is
    a separate quadratic term in the same function, which that fix leaves
    standing. A count gate written for T98.25 can price both.
  - **R-n-core-1 beside M27/T27.10's clamp.** The raw offset kept past the
    end is T27.10's design; the wheel arm is the one reader that compares
    against it rather than the used offset.

## 8. Found while closing

Defects found while building or closing M99's fixes
(`docs/plan-review-fixes-a78486f0.md`) are filed here as `R-n-close-<n>`,
each with a ledger row in the plan's appendix, under the plan's Q12 cap.

**R-n-close-1: `check_static_plants.sh` refuses a planted check whose
recipe `static:` names on a continued line: it reads the continuation as a
command.** S4, confirmed, shown by T99.22's second case.
`scripts/check_static_plants.sh`. Filed by T99.22.

- **Claim.** T98.7 read the recipe closure from `just --dump`'s graph "so a
  dependency spelled on a continued line is not missed", and read each
  recipe's body from the justfile's text: every indented line after
  `static:` up to the next recipe. With `static: \` and `    planted-dep` on
  the next line, the text parse took `planted-dep` for a command and
  refused it as an unplanted check. The hole direction held (the dependency
  was followed and its unplanted check named); the accepting direction did
  not, so a correct justfile failed `just static`.
- **Showing.** In the selftest copy, `static: \` then `    planted-dep`,
  and `planted-dep:` running `./scripts/check_no_unsafe.sh` (planted):
  `just --dry-run static` lists `./scripts/check_no_unsafe.sh` first, and
  the check answers "`planted-dep` is in `just static` or `just scans` with
  no plant ... 69 checks ... 63 planted, 5 self-tests of canned input, 1
  with neither", exit 1.

**R-n-close-2: The `stack-sibling-level-local` plant's EXPECT matches
`check_stack.sh`'s green output.** S4, confirmed, shown by T99.24's runner
refusal. `scripts/selftest/plants/build/stack-sibling-level-local.sh`.
Filed by T99.24.

- **Claim.** M98/T98.24's plant names a sibling-bearing series going red:
  `sweep: cold frame, (column|row) with ([2-9]|1[0-9]) children: (depth
  [0-9]+ used|fitted [0-9.]+ B a level)`. Its second alternative is the
  wording `check_stack.sh` prints for every series, green or red, so any
  red run of the check (a budget, a headline, any series) read as this
  plant's by name. R-n-gates-4's shape, in the build tier.
- **Showing.** The check's green baseline (`target/selftest/logs/build`,
  the last full run): "stack: sweep: cold frame, column with 2 children:
  fitted 334.2 B a level over depths 3-16, largest step 336 B, model slope
  336 B, least room 224 B", which the EXPECT matches.

**R-n-close-3: The `stack-sibling-level-local` plant grows single-child
levels too, so M97's single-child sweep alone could see it.** S4,
confirmed, shown re-running the plant for R-n-close-2.
`scripts/selftest/plants/build/stack-sibling-level-local.sh`. Filed by
T99.24.

- **Claim.** M98/T98.24's plant says its 64 B local is "kept where the
  level has more than one child and folded away where it has one, so the
  single-child column ... measures what it did, and only a sweep over
  levels with siblings can see it". The array was made by `black_box`
  before the branch, so every level kept it, and the plant did not show
  that the sibling-bearing sweep is needed. The setup silently did not
  happen.
- **Showing.** Under the plant, check_stack.sh's single-child column read
  "fitted 366.4 B a level ... model slope 312 B, least room -576 B" (green
  302.4 B, least room 224 B), with 54 single-child `depth N used .. above
  the model` lines.

**R-n-close-4: `Repeat` declines the reveal request, so a row half past
its box cannot be revealed.** S3, confirmed, shown by T99.5's sweep.
`crates/fulgurite/src/repeat.rs` (`Repeat::on_event`). Filed by T99.5
(1 of Q12's 10 for M99a).

- **Claim.** `docs/reveal-decision.md` §1: "a node that scrolls answers
  it". A repeater scrolls (its wheel arm, its keyboard) and had no
  `Event::Reveal` arm, so once `input.scrollIntoView` reveals a row through
  the framework (naming the repeater and the row's rect), nothing moved.
  The decision doc's §4 had excluded it because no focusable node lives in
  a row; the agent's method is the second asker, which the exclusion did
  not foresee.
- **Showing.** `reveal_axes.rs`'s fixture, a 6-row repeater of 34 px rows
  in an 80 px box, row 2 at y 204..238 against the box's 136..216: with the
  arm removed, `#list > %2` answers moved false, reachable false, bounds
  unchanged; the `DataGrid`'s row `#grid > %4` (348..372 against
  224..352) the same, since its rows are a `Repeat`.

**R-n-close-5: an unwired `Video` and `LinkedMarkdown` advertise the
action their missing handler would serve.** S3, confirmed, shown by
T99.7's gate. `crates/fulgurite-widgets/src/video.rs` (`Video::observe`,
`SeekTrack::observe`), `crates/fulgurite-widgets/src/rich.rs`
(`Markdown::observe`'s links). Filed by T99.7 (2 of Q12's 10 for M99a).

- **Claim.** M92/T92.99: "Only a wired button can be clicked": a control
  with no handler announces no action it would then ignore. `Button` and
  `Toggle` follow it; `Video` and the links, which report the same
  `NodeStats::unwired` (`W1014`), did not.
- **Showing.** The catalogue's video has no `on_seek` and its paragraph no
  `on_link`: the video's SetValue left the time at "0:05 / 1:05", the
  track's Increment, Decrement and SetValue left it at 0.0769, and the
  link's Click was refused, each advertised to the platform.

**R-n-close-6: a closed `MenuBar`'s Increment and Decrement move a title
nothing publishes.** S3, confirmed, shown by T99.7's gate.
`crates/fulgurite-widgets/src/menu.rs` (`MenuBar::observe`). Filed by
T99.7 (3 of Q12's 10 for M99a).

- **Claim.** M97/T97.7: a reader "steps the roving title as Right and Left
  do". On a closed bar the step changed `title`, which is drawn only while
  the bar has focus and was in no published field: the value stays the
  title list, no title is selected, the bar has no active descendant.
- **Showing.** The catalogue's two-title bar: Increment and Decrement each
  answered handled, and the value ("File,Edit"), the selection and the
  active descendant read the same before and after.
