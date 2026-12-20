# Results: CI time (2026-10-08)

The owner asked for `just ci` to fit a GitHub runner -- "a few minutes
MAX" -- and chose (2026-10-08) to keep the full suite local (`just ci`)
with GitHub running a fast subset. This file owns the numbers.

## Where the time went (`ac98b18`, the last green record)

| step | s |
|---|---:|
| `live` | 7 060 (of which `widget-drive` 6 247) |
| `selftest-live` | 597 |
| `adversary-plant` | 420 |
| `selftest-slow` | 341 |
| `dev-shape` | 245 |
| `selftest-build` | 216 |
| everything else | < 65 each |
| **total** | **9 236** |

## Fix 1: one write per agent reply

`docs/results-agent-transport.md` §8: every request cost ~41.6 ms of
Nagle and delayed ACK. One `Boundaries` leg ~1 000 s -> 158 s.

## Fix 2: hover intent delivered, not slept for

After fix 1, 119 s of the 158 s leg was `time.sleep`: 76 s the
secondary-button leg's 0.7 s rest after each hover (109 of them), so the
hover intent `LINGER_MS` later could not land between its two hashes; 22 s
`_settled_hash` polling every 100 ms. `input.hover` with `rest: true`
delivers the intent at once (`Host::rest_now`), and `_settled_hash`
reads the hash, pumps once through `ui.waitSettled`, and reads it again
20 ms later until two reads agree.

**It first waited for `settled`, and that was wrong**: a toast is ticked
on every frame of its 3 s life, so the window reports unsettled while its
pixels hold still, and the wait outlived the toast it was to measure. The
scale-2 leg at `59c32d3` failed `Toast/Save shows a toast` with "no damage
over the widget, 128 frames presented" (175 polls, about 3 s); 3 of 3
runs alone red, the harness before `014d321` green. Without the gate, 3
of 3 green, and both full legs below.

| measure | value |
|---|---|
| `rest_now_delivers_hover_intent_without_waiting`, injected (`rest_now` leaves the clock) | tooltip open `false` -- red by name |
| widget drive `Tooltip`, harness hovering without `rest` or the sleep | 2 FAIL (the intent landed inside the next action) |
| one full `Boundaries` leg, both fixes | **61 s**, 0 failed, 184 actions, secondary checked 88 |
| one full `Boundaries` leg, settle without the gate | 60 s, 0 failed |
| one full `Boundaries+scale2` leg (`FULGURITE_DRIVE_FULLCHECK=1`) | 85 s, 0 failed |

The 61 s was taken while nothing else ran a window but with a stopped CI
run's machine just released; it is indicative, not a K86b measurement.

The sleeps left in `scripts/drive/widgets/{image,video,surface}.py` time
real playback and a toast's dismissal; they are what those actions test.

## A hung step

The `e446ea2` run's `gpu` step hung for **21 h**: every test in
`fulgurite-wgpu`'s `parity` binary blocked on a futex, 2 GB of GPU
memory held, beside the NVIDIA driver's own `vkcf`/`vkps`/`vkrt` threads.
**The cause is no reachable X server**, not T89.10: the run's `DISPLAY`
(`:73`) had gone.

| `parity` binary, 30 s timeout | hung |
|---|---:|
| `DISPLAY=:0` | 0 / 38 |
| `DISPLAY=` | 8 / 8 |
| `DISPLAY=`, `--test-threads=1` | 0 / 1 (3.6 s) |
| `DISPLAY=`, at `a8f5b2c` (before T89.10) | 5 / 5 |
| `DISPLAY=`, under `cargo nextest` (a process per test) | 0 / 1 |

So: concurrent headless device creation in one process, with no display,
deadlocks inside the driver. `just ci` now bounds every step
(`CI_STEP_TIMEOUT`, default 3600 s), so a hang costs an hour at most and
names its step.

## nextest

The workspace's default shape, built, `--tests --lib --bins`, `DISPLAY=:0`:

| runner | wall | tests |
|---|---:|---|
| `cargo test` (410 binaries, one at a time) | 39.7 s | 1 731 passed |
| `cargo nextest run` (a process per test) | 7.85 s | 1 731 passed, 5 skipped |

The 5× is test execution only; most `cargo test` steps in `just ci` are
compile-bound. nextest does not run doctests, so `cargo test --doc` runs
beside it. `scripts/check_test_counts.sh` lists tests from a `--no-run`
build and needed no change.

**Adopted (2026-10-09)** where it pays or where it prevents a hang:

- `dev-shape`'s workspace run, `cargo test --workspace --exclude
  fulgurite-wgpu`, measured 36.5 s for 1,715 tests. It is now `cargo
  nextest run` (1,701 tests, 7.4 s) plus `cargo test --doc` (14
  doctests, 2.2 s). Three nextest runs were all green, with no flakes.
- `gpu`'s whole-binary runs (`-p fulgurite-wgpu`, the `shaping`
  `parity`, the `shader` `shader`/`parity`/`alloc`). `just gpu` with
  `DISPLAY` empty passes now; under `cargo test` it hung at the `shaping`
  `parity` line, killed after 8 min.
- `.config/nextest.toml`: a test is flagged slow at 60 s and killed at
  4 min. The slowest test in the workspace takes 7.1 s (a trybuild UI test).
- `cargo-nextest` is a required tool: `scripts/probe.sh nextest`, in `just
  ci`'s probe, exits 1 with the install line when it is missing.
- Kept on `cargo test`:
  - the single-crate and single-test lines that grep `--nocapture`
    output or `--list`, which are compile-bound;
  - `scripts/test_crates.sh`, which builds each crate alone to catch
    feature unification and parses libtest's counts.

| injection into `just dev-shape` | result |
|---|---|
| a test asserting `1 + 1 == 3` | exit 100, `FAIL fulgurite-text::zz_inject injected_failure` |
| a test sleeping 30 s, limit set to 2 s × 2 | exit 100, `TIMEOUT [4.003s] … injected_hang` |
| a doctest asserting `1 + 1 == 3` | exit 101, `lib.rs - (line 1) ... FAILED` |
| `PATH` without `cargo-nextest`, `probe.sh nextest` | exit 1, the install line |

## `just ci` after the fixes (`59c32d3`, warm target)

| step | `ac98b18` (cold) s | `59c32d3` s |
|---|---:|---:|
| `live` | 7 060 | 1 175 |
| of which `widget-drive`, six legs | 6 247 | 395 |
| `selftest-live` | 597 | 205 |
| `adversary-plant` | 420 | 85 |
| `selftest-slow` | 341 | 352 |
| **total** | **9 236** | **2 138** |

The cold run at `071f32a` (whose `live` stopped at once on the list
check) measured the compile-bound steps: `dev-shape` 267, `selftest-build`
227, `tray-symbols` 112. `live`'s largest scripts after `widget-drive` are
`idle-count` (266 s, a timed idle window by design), `hot-window-drive`
(105) and `tasks-drive` (72).

## selftest-slow (2026-10-09)

Its two plants (`scripts/selftest/plants/slow/`) each run `just
const-budget` three times with a quadratic planted in the const tables,
and each run compiled to the end: 350 s at `58865bc`. A timed build past
5,000 ms is red whatever it would have taken, so the build is now stopped
at 6 s (`timeout`), and stopping it is the red.

| measure | before | after |
|---|---:|---:|
| `just const-budget`, unplanted | 499–590 ms, pass | 499 ms, pass |
| `scripts/selftest/run.sh slow` | 350 s | **44 s** |
| each planted run | ran to the end, red | `stopped at 6003 ms, over the 5000 ms budget`, red |

Both plants still read `run2 red=1 run3 red=1`, the reruns the plant
exists for (R11-F5).

## idle-count (2026-10-09)

The window leg settles 20 s and then watches 60 s twice, and the two
daemon legs watch 60 s each: 266 s in `just ci`. Only the daemon legs
assert anything (K89d); the window leg's counts are the Idle figures in
`docs/results-frame-cost.md`, measured at 60 s, which a bare `just
idle-count` still does. `just live` now passes 15 s.

| `scripts/idle_count.sh 15`, on `:73` | result |
|---|---|
| as committed | exit 0, **87 s**; daemon still: frames 0, loop wakes 1 (bound 0, 2); daemon timer: 125 frames for 125 periods (bound 126) |
| injected: the still daemon's `wake_in_ms` answers 5000 ms | exit 1, `K89d FIRED`, frames 3 (bound 0), loop wakes 4 (bound 2) |

What the shorter window gives up is a stray wake rarer than one in about
15 s. The daemon's own legs and the 60 s run catch that.

## Tier 1 (2026-10-09)

`just ci-fast` is what `.github/workflows/ci.yml` runs, as three
parallel jobs: lint (`static`, `deny`, `release-shape`, `lint-fast`),
test (`test-fast`) and live (`live-fast`). `CARGO_PROFILE_DEV_DEBUG` is
`line-tables-only`, not `0`, because at `0`
`panic-app::recover every_site_is_caught_reported_and_recovered_from`
fails with "no application frame in the backtrace".

**On the reference machine, 4 CPUs** (`taskset 0-3`,
`CARGO_BUILD_JOBS=4`, `CARGO_INCREMENTAL=0`), with dependencies cached
and the workspace crates cleaned, as rust-cache leaves them:

| recipe | full debug info | line tables |
|---|---:|---:|
| `static` | 9 s | – |
| `deny` | 1 s | – |
| `release-shape` | 15 s | 15 s |
| `lint-fast` (clippy) | (inside `test-fast`) | 23 s |
| `test-fast` | 215 s (clippy included) | 143 s |
| `live-fast` | 65 s | 67 s |

**In a clean `ubuntu:24.04`**, one container per job, each on its own
4 CPUs, as user `runner`, from no cache at all (the first run's worst
case). Each container installs only what its job's steps install,
on top of git, curl, a C toolchain, python3 and sudo. What it found
before it went green:

| finding | fix |
|---|---|
| `check_locks` called a good lock stale: `--offline` with no index | asks again online, `--locked` (`3aae94c`) |
| `check_tray_cost`: `cargo tree --offline` with no sources | `check_locks` fetches them first (`2c94799`) |
| `deny`: no advisory database; resolved offline too | fetched when absent; a non-verdict is named (`2c94799`) |
| `static`: `scripts/ui_check.py` needs Pillow | `python3-pil` in the job |
| `live`: the launcher runs `ss` | `iproute2` in the job |
| `markdown_bullet a_bullet_is_centred_on_the_x_height`: 1.5 px off on DejaVu, bound 1.0 | Noto in the job; `BULLET_DROP` is a constant for one face (its rustdoc says so); deriving it from the face is not built |

**Green from nothing, at `1459051`**, three containers in parallel:

| job | steps | wall, no cache |
|---|---|---:|
| lint | `static` 15 s, `deny` 1 s, `release-shape` 18 s, `lint-fast` 40 s | 86 s |
| test | `test-fast` 183 s, 1,701 passed | 194 s |
| live | `live-fast` 146 s | 157 s |

The push waits for the slowest job, about 3 min 15 s here, before apt and
toolchain setup. A GitHub vCPU is slower than an i9 thread, and
rust-cache removes most of the dependency build, which is most of each
figure. **Not yet measured on GitHub** (no remote). One test-job run died
on `rustc interrupted by SIGSEGV` inside LLVM's bitcode reader, building
a test that compiled in the run before and the run after. That joins the
compiler SIGILL already recorded on this machine (AGENT.md, M89b) as a
host fault, not a repository one.

## `just ci` at the end (`1459051`, warm target)

`just ci-verify 1459051` green: 30 steps, 0 failed, 0 skipped.

| step | `ac98b18` s | `1459051` s |
|---|---:|---:|
| `live` | 7 060 | 889 |
| `selftest-live` | 597 | 205 |
| `adversary-plant` | 420 | 85 |
| `selftest-slow` | 341 | 43 |
| `dev-shape` | 245 (cold) | 90 |
| `selftest-build` | 216 (cold) | 119 |
| **total** | **9 236** | **1 724** |

## M103a: where the time goes, and what a cache could skip (`46f396a9`, 2026-12-19)

`docs/plan-ci-time-m103.md` T103.0 and T103.1. One `just ci --measure` and
one plain `just ci` at `46f396a9`, back to back on `:73`, warm targets.

**K103.0 holds: the recorder's cost is +4.9% at most** (5,791 s measured
against 5,520 s plain; bound +5%). That is an upper bound on the recorder:
- the plain run went second at the same SHA, so its caches were warmer;
- the cargo shim, not the recorder, carried most of it. Its build half
  dropped nextest's `--config`, so `shell-debug-assertions` prebuilt a
  second profile (+74 s on the step), and it doubled `--no-run` on 42
  `test --no-run` lines, so those prebuilds failed. Both are fixed in the
  commit that records this.

Steps that run no cargo move by noise: `live` −26 s, `static` −2 s. The
plain run failed `live` on `mobile-drive` alone, on R-g-close-55 (an
activity relaunch during the drive), not on the instruments. The recorder
overflowed its inotify queue in no step.

**Compile against run** (the shim's split, seconds summed per step):

| step | build | run |
|---|---|---|
| `selftest-build` | 596 | 1,739 |
| `dev-shape` | 10 | 411 |
| `test-crates` | 1 | 329 |
| `gpu` | 1 | 141 |
| `selftest-live` | 136 | 0 |
| `shell-debug-assertions` | 68 | 73 |

Warm, every step but the selftest copy is run time, not compile time.

**The selftest tiers** (the runner's `times.tsv`):

| tier | baselines | plants |
|---|---|---|
| build | 88 in 1,096 s | 229 in 1,481 s |
| live | 5 in 78 s | 8 in 144 s |
| static | 50 in 24 s | 134 in 96 s |
| slow | 5 in 24 s | 7 in 70 s |

`selftest-build`'s baselines are 42% of the step, and the largest one,
`shell_debug_assertions.sh` (155 s), is also a step of its own. That
repeat is T103.3's.

**What inotify missed, as pre-registered.** A warm cargo step opens no
source: `firmware`, `gpu`, `thumb` and twenty others record 55 to 70
files, all manifests and scripts. Cargo's dep-info (18,075 `.d` files in
the CI worktree's target) names 979 of 1,044 tracked `.rs` files, and
every non-Rust input an `include_*` reads: 34 `.lss`, 4 `.wgsl`, a
`.ttf`, a `.gif`, a linker script. The 65 it does not name are trybuild
fixtures, the source index's spelling corpus and `benches-competitive`,
which builds into its own target. rustc writes workspace paths relative,
so a reader that keeps only absolute paths finds 331 and is wrong.

**K103.1 fires: docs-only commits would still re-run 59.2%** (bound
50%). Over the last 200 first-parent commits, keyed on the recorded read
sets alone (an upper bound on what a cache skips, since dep-info only
adds to a key):

| | re-run per commit |
|---|---|
| all 200 commits | 4,247 s of 5,791 (73.3%) |
| the 83 docs-only commits | 3,428 s (59.2%) |
| the same, without the selftest tiers and `adversary-plant` | 71 s (1.2%) |

The whole of it is the selftest tiers (3,357 s together). Each copies
every tracked file into its own tree (`scripts/selftest/run.sh`, `rsync
--files-from`), so its read set is 99% of the repository and every commit
touches it. A step-level key cannot see past the copy to what a plant
depends on. As written, M103c is not built and M103 ships M103b alone.
Keying each plant on its own reads instead of the step's is a different
cache, and it is the owner's to queue. The strace samples and T103.2 were
for M103c's and M103d's keys, so they wait on that ruling.

## M103b: the first two tasks in `just ci` (`1193d141`, 2026-12-20)

One full run, the live lanes' first (each lane copy built cold). Against
`46f396a9`'s plain run:

| | `46f396a9` | `1193d141` |
|---|---|---|
| `selftest-build` | 2,740 s | 2,267 s |
| `live` | 1,126 s | 585 s |
| the whole run | 5,520 s | 4,629 s |

- **T103.3:** the 5 baselines it predicted (`gpu`,
  `shell-debug-assertions`, `stack`, `observe-inlining`,
  `release-shape`) each took their step's log; the other 83 ran.
- **T103.4:** 29 jobs in 4 lanes, planned at 292 to 296 s each; the
  slowest finished at 585 s, with every lane copy building cold.
  A warm figure needs a second run.
- **One failure, `device-lost`, and the lanes caused it.** Its click
  check saw 0 px change in window 1 though the count went up.
  - **The first reading was wrong.** I blamed the fixed 0.5 s sleep
    before the read. That sleep did break the load-independence rule, so
    it now waits for the count and the pixels, with a 10 s ceiling. But
    the next run (`435e01d2`) failed the same way after the full wait.
  - **The cause:** a lane's nested Xephyr has no window manager, so both
    windows open at +0+0, and the detail window covers the list's
    `#count`. `xwd -id` reads what the screen shows. It failed every time
    on a hand-started nested Xephyr. Both windows sat at `+0+0` there.
  - **The fix:** the drive raises window 1 with `XRaiseWindow`, and waits
    until two reads of its image agree, so the expose repaint is not
    taken for the click's.
  - **Checked:** nested, 91 px changed; with the click removed, it fails
    by name (`'34' -> '34'`, 0 px); and on `:73` directly it still
    passes.
- **The second run (`435e01d2`) is not a figure.** I edited
  `scripts/ci.sh` while it ran, and bash read the edited file: a syntax
  error at its end, after `selftest-build` 2,283 s and `live` 361 s
  (warm, its one failure the one above). Its `dev-shape` also failed
  once, unattributed: `agent_transport`'s child could not bind
  127.0.0.1:7864, already in use.

## T103.14: plant-level keys, and K103.1 judged again (`33e30fde`, 2026-12-20)

One `just ci --measure` run, with the selftest runner recording each
plant and baseline as its own unit (the runner's SELFTEST_READS). The whole run took
4,487 s. `selftest-build` took 2,269 s, and `live` took 362 s with warm
lane copies. `device-lost` passed in its lane.

- **One failure, not a code defect: the plant
  `build/watch-rs-under-src-only` went red for another reason.** The
  watcher test credited any build request to the file it had just
  written, so a late event from its control landed in the next case's
  window. Fixed in `271c1365`: each case now counts only a request that
  names its own path. The race shows up on a quiet machine too.
- **The replay** (`scripts/ci_replay.py`) re-ran the last 200 commits
  against this run's keys. `--cargo-wide` keys every step or unit that ran
  cargo on every tracked file of the Rust trees, so no real key can be
  wider than it. The two rows bracket what a cache with dep-info would
  re-run.

| keys | all 200 commits | 80 docs-only commits |
|---|---|---|
| whole steps (T103.1's rule) | 85.2% | 74.1% |
| whole steps, cargo-wide | 88.0% | 74.1% |
| **a unit per plant and baseline** | **47.3%** | **19.7%** |
| a unit per plant and baseline, cargo-wide | 61.4% | 19.7% |

- **K103.1 holds on plant-level keys.** Docs-only commits re-run 19.7% at
  either bound, against its 50% line, so M103c is built (T103.7–T103.11).
  At `46f396a9`, with keys per step, it read 59.2%. This run reads 74.1%
  on the same rule, because the lanes copy the tree too.
- **Where docs-only commits still spend their time:** `live` 362 s,
  `selftest-live` 229 s and `adversary-plant` 99 s. Each re-runs on every
  docs commit, because each copies the whole tree and so reads all 165
  docs files. That is K103.1's cause again, one level up. Then
  `selftest-build` 72 s of 2,269 and `selftest` 49 s of 197 (the plants
  that check docs).

## M103c: the cache built, and the first runs that could reuse (2026-12-20)

T103.7–T103.11 are built (`scripts/ci_cache.py`). The first full runs
found three defects, each fixed before a figure was taken:

- **The logs were wiped per run at a commit**, so no candidate's log
  survived: logs now go to a content-addressed store (`9bbc70ad`).
- **A later run at the same commit overwrote the record** a reuse was
  judged from: every run's record is kept under `target/ci/runs/`
  (`63ec432d`).
- **The runner's reset inside a plant was charged to the plant.** Run A
  (`c147e08b`) keyed 312 build and 186 static units. Replayed against the
  next commit, which adds one doc, 364 keys failed on "a directory it
  listed changed: docs": 230 of 313 build units listed every directory,
  because the reset's `git clean` walks the whole copy. It is its own
  unit now (`d7771c57`). On three static plants, the directories listed
  fell 236 to 1, 236 to 143 and 393 to 356, and none lists `docs`.

Run A also failed `mobile-drive` in lane 2 on an ANR and an activity
relaunch, which is R-g-close-55's shape under four lanes. Its record is
red, so it is no candidate.

**The seed run, `d7771c57`:** 41 steps, 0 failed, 0 reused, as it must
be, because the code digest was new. The steps summed to 4,426 s. The
run that reuses from it is the next commit, which edits docs only.

**Run C, `7d24aee2`, the docs-only commit after the seed:** 41 steps, 0
failed, 33 reused, 1,101 s of wall time, against the seed's 4,426 s of
steps. `ci-verify` accepts it, and `ci-verify --close` refuses it, naming
the first reused step. Matched units by tier: static 174 of 186, build
312 of 317, slow 12 of 12, live 0 of 13.

| step | run C | seed |
|---|---|---|
| `live` | 358 s | re-run, tree copy |
| `selftest-build` | 331 s | 2,269 s at T103.14 |
| `selftest-live` | 228 s | re-run, tree copy |
| `adversary-plant` | 98 s | re-run, tree copy |
| `selftest` | 42 s | |
| `static` | 38 s | runs by name |

- **What is left on a docs commit is what T103.14 predicted:** `live`,
  `selftest-live` and `adversary-plant` copy the whole tree, so they read
  every doc, 684 s together. `selftest-build` still spends 331 s with 312
  of 317 units matched. That time goes to the copy's own setup and to the
  five units that ran.
