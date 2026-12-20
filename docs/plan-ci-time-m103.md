# M103: CI time -- run what a change touches, and run it side by side

> Written 2026-12-18 at the owner's request: `just ci` "takes forever",
> and the owner asked where it can come down and whether it can cache, so
> that a run re-runs only what changed or what a change touches. **Q1 is
> DECIDED (the owner, 2026-12-18): a run may reuse a step's result from an
> earlier green run, except at a milestone close**, which must cite a run
> that reused nothing (§3, T103.9). **Q2–Q5 DECIDED 2026-12-18, all as
> recommended** (§4), and the owner said to start M103a.
> **Base: `35155e29`** (K2's milestone base, M95/T95.12).

## 0. Where it stands

Re-read at `35155e29` from the records under `target/ci/`, 2026-12-18:

- **A green run takes 86 to 126 minutes**: 5,162 to 7,581 s over the last
  five records (`b0ce7b3a`: 5,567 s, 41 steps). At `1459051` (2026-10-09,
  `docs/results-ci-time.md`) it took 1,724 s over 30 steps.
- **The 41 steps run one after another** (`scripts/ci.sh` §2), on a
  machine with 32 threads.
- **Four steps are 81% of the run** (`b0ce7b3a`):

  | step | s | `1459051` s |
  |---|---:|---:|
  | `selftest-build` | 2,527 | 119 |
  | `live` | 1,164 | 889 |
  | `dev-shape` | 500 | 90 |
  | `test-crates` | 340 | (not a step) |
  | everything else (37 steps) | 1,036 | |

- **`selftest-build` grew 21×** because its plants did: 19 build plants
  on 2026-10-12, 72 on 2026-12-06, 229 now (M97 to M100's gates, each with
  its plants). Its 2,527 s are two parts, read from the CI copy's plant
  logs (each log's write time minus the one before it):
  - **88 baseline checks, 1,018 s.** Before any plant runs, each distinct
    check is run on the unplanted copy and must be green (the accepting
    direction, `scripts/selftest/run.sh` step 1). The slowest are a
    `cargo test` of the event matrix's `cancel` (187 s), `just fonts`
    (178 s), `just gpu` (175 s) and `shell_debug_assertions.sh` (73 s);
    the median is 1 s. **Inside `just ci` several of these are a step
    the same run has already passed on the same tree**: `just gpu` is the
    `gpu` step, `check_stack.sh` is `stack`, `just release-shape` is
    `release-shape`.
  - **229 plants, 1,505 s**, a mean of 6.6 s; the slowest are
    `cancel-grid-thumb` (187 s), `watch-rs-under-src-only` (82 s) and
    `shell-debug-assertions-key` (69 s).
- **`live` is 24 drives in series**; `widget-drive` is 422 s of it and
  `idle-count` 139 s. Each drive is its own process on its own port.
- **42% of commits touch no code.** Of the last 200 commits, 83 touched
  only `docs/`, `book/` or `AGENT.md`, and 20 more only `scripts/` or the
  `justfile`. Each pays the whole run.
- **Not known**, and §2's first task measures it: how much of each step
  is compiling and how much is running. Most recipes build with `-q`, so
  the logs do not say.

## 1. The protocol

M102's (`docs/plan-cleanup-m102.md` §1) applies, with three additions:

1. **A reused result is never a pass that ran.** Every record names, for
   each step, whether it ran or was reused, and if reused, the run it came
   from and the key that matched. `ci-verify` reads that, not the exit code.
2. **The cache is a gate, so it is shown red first.** Every way a key can
   go stale (§2, T103.10) is planted and must make the step run. A plant
   that leaves a step reused when it should have run blocks M103c.
3. **Timings here are measurements, not gates** (the owner's rule,
   2026-11-21). A wall-clock figure goes in `docs/results-ci-time.md`
   and a kill rule reads it; nothing in `just ci` judges a duration.

## 2. The tasks

### M103a — measure first

**T103.0 — one instrumented run.** `just ci` at the base, with:
- **a read recorder**: inotify on the CI worktree's tracked directories
  (213 at the base; `target/` excluded), from Python through `ctypes`, so
  nothing is installed. Each step's set of opened files and listed
  directories is written beside its log. Steps run one at a time, so a
  read belongs to the step that was running;
- **a compile/run split**: a `cargo` shim first on `PATH` that logs the
  time each invocation spends building (up to cargo's own `Finished`
  line) apart from running;
- **per-plant and per-baseline times** from the runner, not from log
  write times.
The recorder's own cost is measured against an uninstrumented run at the
same SHA.

**What inotify cannot see, written before the run.** inotify reports an
`open`, not a `stat`. Two kinds of read are invisible to it:
- **a warm cargo build.** A fresh fingerprint compares a source file's
  modification time and never opens the file, so a no-op build records
  no sources at all. Keyed on inotify alone, a code change would not
  invalidate a cargo step: the worst way to be wrong.
- **an existence check** (`[ -f "$doc" ]`, `os.path.exists`): deleting
  or adding such a file changes nothing the recorder saw.
So T103.0 also takes **ground truth for a sample of steps under `strace
-f -e trace=%file,execve`**, one CLI-only step, one cargo step and one
script-heavy step at least, and lists every path strace saw that inotify
did not. And it reads cargo's dep-info files (`target/**/*.d`) for every
source a build depends on outside its package's directory (an
`include_str!` of a doc, a `.lss` file). T103.7's key is written from
those findings: cargo's inputs from dep-info or the whole workspace's
source trees, never from inotify alone. **K103.0:** over +5% of the total, the recorder is rebuilt
(fanotify with the owner's permission, or a per-step `strace -e
trace=openat,execve`), before anything relies on it.

**T103.1 — replay the last 200 commits.** For each, which steps' read
sets the commit's diff touches, so which steps a cache would have run,
and the seconds that would have saved. **K103.1:** if docs-only commits
would still re-run more than half their time, M103c is not built and
M103 ships M103b alone.

**Measured 2026-12-19 at `46f396a9`** (`docs/results-ci-time.md`, "M103a"):
K103.0 holds (+4.9% at most, most of it two shim defects, fixed); **K103.1
fires**, docs-only commits re-running 59.2%, all of it the selftest tiers,
whose whole-tree copy every commit touches. M103c and M103d are not built
as written; a per-plant key is a new task for the owner to rule on. The
strace samples and T103.2 fed those keys and wait on that ruling.

**T103.2 — are test binaries reproducible here?** The same SHA built
twice in the CI worktree, test binaries compared byte for byte. Decides
whether M103d can key on a binary's hash.

### M103b — stop repeating work, and run side by side (no cache)

**T103.3 — baselines reuse the run's own steps.** Inside `just ci`,
`scripts/ci.sh` hands the selftest runner the steps already passed at
this SHA, with their commands. A baseline whose command is exactly a
passed step's recipe skips, and says which step it took. Red: a plant
whose baseline differs from a step by one argument must run.

**Done 2026-12-20.** `scripts/selftest/passed_steps.py` names the
baselines that are a passed step: `just S` (S and its dependencies
passed) or S's one-line body, compared as argument lists. The runner
takes their green output from the step's log. On T103.0's run it would
have reused 5 of the build tier's 88 baselines, 384 s: `gpu`,
`shell-debug-assertions`, `stack`, `observe-inlining`, `release-shape`.
The other 83 are filtered test runs, which no step runs exactly; they are
T103.14's. `runner_selftest.sh` holds the matcher both ways on a canned
justfile: one argument more must run, and so must a failed step, a skipped
step, a failed dependency and a piped body.

Measured in `just ci` at `1193d141`: the 5 baselines took their steps'
logs, and `selftest-build` read 2,267 s against 2,740 at `46f396a9`
(`docs/results-ci-time.md`, "M103b").

**T103.4 — live drives on several displays.** `scripts/live.sh` runs its
drives across N Xephyr displays (`:73` and up), each with its own port
range, and `widget-drive`'s two strategy legs on two of them. The
load-independence rule already shows every leg passing under twice the
core count of busy loops (`docs/results-load-independence.md`).
**Restart each display between long series** (M97c's leaked
render-device handles), and keep it the run's own (M96's note).

**Built 2026-12-20 (`scripts/live.sh`, its lane count 4 in
`ci.sh`).** Every live script runs what it built from a fixed
`target/debug` or `target/release` path, and half of them build between
legs, so lanes cannot share one target. Lane k > 0 is a copy of the tree
in `target/live-lanes/<k>`, synced as the selftest copy is, with its own
`target/`. Its display is a Xephyr nested in the run's own display, so
no lane opens a window on the desktop, and each run starts its own and
stops it, which covers the restart rule. `widget-drive` is one job per
leg. Jobs go to lanes longest first, by fixed weights, so each lane builds
the same binaries every run. A lane that reports nothing fails its jobs
by name.

Measured in `just ci` at `1193d141`, the lanes' first, cold build: `live`
585 s against 1,126 at `46f396a9`. One drive failed there, `device-lost`,
and the lanes did cause it (`docs/results-ci-time.md`, "M103b"). A lane's
nested Xephyr has no window manager, so both of the drive's windows open
at +0+0 and the second covers the first's `#count`. `xwd` reads the
screen, so the click's frame was there but covered. The drive now raises
the window it reads.

**T103.5 — plants across copies.** The build tier runs on K scratch copies
instead of one. Each copy needs its own `target/`, so this costs disk:
**K103.5**, the copies together may not exceed Q2's budget. Measured
with and without a shared compiler cache (`sccache`) across the copies.

**T103.6 — steps in lanes.** `ci.sh` schedules steps by what they hold:
the cargo build lock of `target/ci/wt/target`, a display, the
emulator. Steps that hold nothing in common run at once. The record's
step order stays the justfile's; each step logs its start and end.

### M103c — the cache: reuse a step whose inputs did not change

**T103.7 — the recorder in every run.** T103.0's recorder becomes part
of `ci.sh`. Each step's record carries its **read set**: every tracked
file it opened, as a path and the git blob id at this SHA, and every
directory it listed, as a path and the git tree id (so a file added to
a scanned directory changes the key).

**T103.8 — the environment fingerprint.** What a step depends on outside
the tree, in every step's key: `rustc -vV`, `cargo`, `just` and
`cargo-nextest` versions; the probe's capabilities; the cleared
variables (T95.13); a hash of `fc-list`; the GPU driver and the Vulkan
loader's version; the Android SDK, NDK and system image; the Xephyr
version. `Cargo.lock` is in the tree, so the registry is keyed by it.

**T103.9 — reuse, and the close rule (Q1).** Before a step runs, `ci.sh`
looks for the newest green record in which that step **ran**. If every
blob and tree in its read set is the same at this SHA and the
fingerprint matches, the step is not run and is recorded `reused`, with
that run's SHA and the matching key. A reused result is never the source
of a later reuse; only a step that ran is. `just ci --no-reuse` runs
everything. **`just ci-verify --close <sha>` refuses a record with any
`reused` step**, and a milestone's queue entry cites that. The rule in
`AGENT.md` ("a milestone is not done until `just ci-verify` passes")
changes in the same commit to name `--close`.

**T103.10 — the cache's own plants.** Each must make the step run, by name:
- a file the step read, edited;
- a file added to a directory the step listed;
- a file the step read, deleted;
- the fingerprint changed (a fake `rustc -vV` first on `PATH`);
- the candidate record not green, or its step `fail`ed or `skip`ped;
- the candidate's step itself `reused` (no chains);
- a record edited after the run (the record carries its own hash);
- `ci-verify --close` given a record with one `reused` step.
And the accepting direction, in the same session: a commit that edits
only `docs/plan-ci-time-m103.md` re-runs `static` and reuses `thumb`.

**T103.11 — the plants reuse too.** The selftest runner keys each plant
and each baseline the same way: the plant's script, `lib.sh`, and what
its check read under the plant. Same plants as T103.10, at the plant's
level.

**Built 2026-12-20 (T103.7–T103.11)**, `scripts/ci_cache.py`, whose
docstring is the reference. Three places where building it departed
from the text above:
- **The key is not each read file's blob.** A warm cargo build opens no
  source it does not recompile (T103.14's caveat), so a step's reads
  cannot name its sources. Every key holds one digest of every tracked
  file a compile could read: all of them but `docs/`, `book/`,
  `.github/`, the licences and `*.md`. To that it adds the blob of each
  excluded file the step opened, each listed directory and the
  fingerprint. A change outside the excluded paths re-runs every step.
  What the cache skips is what K103.1 measured: the steps and units a
  docs-only commit cannot reach. `ci_cache.py check-includes` (in `just
  static`, planted) refuses a compile-time include of an excluded path.
- **A listed directory is keyed on its entries' names, not its tree
  id.** A tree id moves when any file beneath it changes, and the root
  is listed by nearly every step.
- **A step that runs after a dependency was reused runs it again
  first.** `book` links what `book-deps` left in `target/`, which may
  hold a later commit's build.

The plants of T103.10 are `ci_cache.py --selftest`'s canned cases, one per
line of the list above, each refused by name, plus the accepting case.
`ci_verify.py --selftest` adds `--close`. Fourteen injections, one per
rule, each turn its case WRONG; the commit lists them.
First runs, `just ci --only probe,static,thumb,book-deps,book`: at
`261d93db` every key matched and nothing was reused, because a run clears
its own commit's logs first (the stored logs moved to `target/ci/cache/`,
`9bbc70ad`). At `9bbc70ad` the second run reused 4 of 5 (`probe` always
runs). The first accepting run, at `ca0171a1`, reused nothing: the second
run at `9bbc70ad` had replaced that commit's record with its own, in which
every step was reused, so the run whose steps ran was gone. Every run's
record is now kept in `target/ci/runs/` (`63ec432d`). The accepting case is the
commit that added this sentence.
The first full run reusing from a green seed (`d7771c57`, after the
runner's reset stopped being charged to each plant) is `7d24aee2`, a
docs-only edit: 33 of 41 steps reused, 1,101 s against the seed's 4,426 s
(`docs/results-ci-time.md`, "M103c").

**Known limits, stated where the cache is:**
- A read outside the worktree is seen only through the fingerprint.
  Anything it misses is caught by the next close run, which reuses
  nothing.
- `target/` is not watched: a step that reads an artefact another step
  left reads something derived from sources the other step read. A build
  that is not a function of its sources is a cargo defect the close run
  would expose.
- An emulator or a window server reading files the step handed it is
  seen as the step's own read only if the step opened them first.
- A check that only `stat`s a path (tests for existence) records nothing.
  A docs commit that deletes such a file is seen only if the step listed
  its directory.
- `live`, `selftest-live` and `adversary-plant` copy the whole tree, so
  they read every doc and are never reused on a docs commit (T103.14).

**T103.14 — the plants' own read sets, first (Q6).** One `--measure` run
records each plant and each baseline as its own unit (the runner tells
the recorder, as `ci.sh` tells it of a step). Reads in the copy are
mapped back to tree paths, and the rsync that builds the copy is no
plant's read. T103.1's replay is then run again with plant-level keys:
**K103.1 is re-judged on it.** If docs-only commits still re-run more
than half their time, the cache stops at the plants and nothing else in
M103c is built. The strace samples and T103.2 resume here.

**Instrumented 2026-12-20.** Under `just ci --measure` the selftest
runner starts its own recorder on the copy, and
`scripts/ci_replay.py` replays a measured run, a tier per unit, the rest
per step. Two things the first try showed:
- The copy's files that the sync had just written were "racily clean" to
  git, so every reset re-read them. Each unit then recorded the commit's
  own changes (`AGENT.md`, `scripts/live.sh` in a plant that reads
  neither). The runner now writes the index again in a later second
  before recording.
- The plant file, `lib.sh` and `run.sh` are read outside the copy, so
  the replay adds them to each unit's key.
`ci_replay.py --steps` on T103.0's run gives T103.1's figures again
(73.3%, 59.2%).

**Measured 2026-12-20 at `33e30fde`** (`docs/results-ci-time.md`,
"T103.14"): **K103.1 holds on plant-level keys**. Docs-only commits re-run
19.7%, both as recorded and with every cargo unit keyed on the whole Rust
tree (`ci_replay.py --cargo-wide`, the bound from above). M103c goes ahead.
What docs commits still re-run is `live`, `selftest-live` and
`adversary-plant`, each of which copies the whole tree.

### M103d — per test binary (only if T103.2 says binaries reproduce)

**T103.12.** `dev-shape` and `test-crates` key each test binary on its
hash plus the files it read at run time (recorded per binary as T103.7
does per step), and reuse a binary's result when both match. A change to
`fulgurite-widgets` then re-runs the widgets' tests and those above
them, and reuses the core's. **K103.12:** under a 20% saving on T103.1's
replay of code commits, not built.

### M103e — after

**T103.13.** `just ci` measured on four kinds of commit (docs only,
scripts only, a widget change, a core change), cold and warm, with and
without reuse, into `docs/results-ci-time.md`.

## 3. Rulings

- **Q1 (DECIDED, the owner, 2026-12-18): reuse is allowed, except at a
  milestone close.** A close cites `just ci-verify --close <sha>`, whose
  run reused nothing (T103.9).

- **Q6 (DECIDED, the owner, 2026-12-20): add the per-plant cache.** K103.1
  fired on step-level keys (T103.1), because each selftest tier's copy
  reads the whole tree. M103c is reopened for the plants: T103.14 measures
  plant-level read sets first, then T103.11 is built on T103.7–T103.10's
  record, fingerprint and close rule. M103b goes ahead in parallel.

## 4. Questions for the owner (Q2–Q5 decided 2026-12-18, as recommended)

- **Q2. The disk budget for parallel copies (T103.5).** The CI worktree's
  `target/` is 180 GB and the disk has 112 GB free. **Recommended: 60 GB
  more at most**, with `sccache` shared across the copies, measured
  before it is spent.
- **Q3. How many displays for the live drives (T103.4).** **Recommended:
  4.** More drives at once contend for the GPU and the X server.
- **Q4. Does a reused result expire?** **Recommended: no age limit.** The
  key already says what changed, and the close rule re-runs everything
  at least once a milestone.
- **Q5. Does M103b go first, alone, before the cache is built?**
  **Recommended: yes.** It needs no new trust and its saving is measured
  first; M103c then starts from the shorter run.

## 5. Order

M103a first; its kill rules decide whether M103c and M103d are built.
M103b after T103.0, beside M103c. M103e last. Each half closes on its own
`just ci-verify --close` once T103.9 exists, and on `just ci-verify`
before it.
