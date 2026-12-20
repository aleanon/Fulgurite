#!/usr/bin/env bash
# `just ci`: the whole gate set, run against a COMMIT in a clean worktree,
# with a record of what ran (M43/T43.13, docs/plan-gate-hygiene.md §2.1).
#
#   scripts/ci.sh [--only a,b,...] [--fail-fast] [SHA]    (default HEAD)
#   scripts/ci.sh --print-env    what survives step 0's clearing (T96.8)
#
# WHY. There is no git remote, so `.github/workflows/ci.yml` (tier 1,
# `just ci-fast`, since 2026-10-09) has never run and a pre-push hook would
# never fire. Until this existed, "the gates are
# green" meant whatever somebody remembered running, in a working tree
# that may not have been the commit, with skips that looked like passes.
#
# HOW.
#
#   1. One persistent worktree per checkout, `target/ci/wt`, so its own
#      `target/` stays warm between runs. It is detached at SHA and cleaned
#      of everything but directories named `target` (`git clean -ffdx -e
#      target`): an ignored directory a recipe depends on -- say
#      benches-competitive/build/ -- does not survive into the next run.
#   2. The steps. **They are derived, not listed**: every recipe in the
#      dependency closure of `check`, in just's order, each run alone with
#      `just --no-deps` so the record names the stage that failed -- read
#      from the justfile AT SHA (`just --dump`), so `ci` cannot drift from
#      `check` the way ci.yml drifted from the justfile. Recipes with no
#      body (`test`) are aggregates and are not steps. Then the ci-only
#      steps in CI_ONLY below, and the capability probe first of all.
#   3. Each step's exit status: 0 pass; 77 skip (M43 §2.2) -- a FAILURE
#      unless FULGURITE_ALLOW_SKIP=1, recorded as a skip either way; anything
#      else a failure. A step that exits 0 but accepted a skip is recorded
#      as a skip too, with what it skipped: **structurally, not from its
#      log** (M94/T94.14, R-h-gates-2). Each step runs with
#      FULGURITE_SKIP_RECORD naming a file, and scripts/requirement.sh --
#      the one place a gate may read FULGURITE_ALLOW_SKIP, which
#      scripts/check_skip_records.sh holds in `just static` -- writes a
#      `WHO: WHAT` line there for every requirement it dropped. A free-text
#      marker used to decide this, and two steps never printed it. All steps run
#      unless --fail-fast. **Each step is bounded** by CI_STEP_TIMEOUT
#      seconds (default 3600): past it, its whole process group is sent
#      TERM, then KILL 30 s later, and it fails as `timed out`. `e446ea2`'s
#      `gpu` step hung for 21 h with no bound (docs/results-ci-time.md).
#   4. **Rule 5, the tree is left clean**: `git status --porcelain` of the
#      worktree AFTER the run must be empty. A recipe that rewrites a
#      committed file (M43/T43.12 found `just test` rewriting a lock) fails
#      the run as `tree changed during the run: <path>`.
#   5. The record, `target/ci/<sha>.json` in the INVOKING checkout (an
#      `--only` run writes `<sha>.only.json`, which ci-verify ignores): each
#      step's name, status, exit code, seconds and `skips` (the lines its
#      skip record held; a record from before T94.14 has none); the capabilities the
#      probe found; FULGURITE_ALLOW_SKIP; the port range; the variables
#      cleared before the steps (`cleared_env`, T95.13); the tree check;
#      and **the driver** (M96/T96.8, R-j-gates-3): `driver`, the blob
#      hash of this scripts/ci.sh as it started, which ci-verify compares
#      with `git rev-parse <sha>:scripts/ci.sh` -- a run takes its driver
#      from the commit it tests, because CI_ONLY, the clearing and the
#      record's format are the driver's, not the justfile's -- and
#      `driver_changed`, true when the file was edited under the running
#      bash (which reads it as it goes; the first run at 6984df0 died that
#      way), which makes the run not green. And one line for the closing
#      commit's body:
#
#        ci <sha>: S steps, F failed, K skipped, tree clean
#
# `just ci-verify [sha]` (scripts/ci_verify.py) checks a record exists
# and is green -- and refuses a record with an allowed skip unless told
# `--allow-skip`, so a green record never hides a skip; and, since
# M96/T96.7, a record whose skip this run refused, whose `green` is false,
# or whose steps are not the full set at SHA (a `--fail-fast` run's).
#
# What it is not: a test of the working tree. Uncommitted changes are NOT
# in the run, and it says so when there are any. Commit, then `just ci`.
#
# Environment: DISPLAY (the live gates open windows on it),
# FULGURITE_LIVE_PORT_RANGE (the ports the live launcher may pick; recorded),
# FULGURITE_ALLOW_SKIP, CI_STEP_TIMEOUT. CARGO_TARGET_DIR is UNSET for the steps: several
# recipes name `target/...` paths, and the worktree's own target/ is the
# warm cache this design depends on.
#
# **Every other variable a gate reads as a knob is cleared before the
# first step** (M95/T95.13, R-i-gates-2): CLEAR_PREFIXES and CLEAR_NAMES
# below. An inherited FULGURITE_DRIVE_LEGS ran one widget-drive leg of
# six, SELFTEST_ONLY one plant of a hundred, FULGURITE_FIRMWARE_PROFILE
# turned every `.text` ceiling into NOT JUDGED -- and the record called
# each a pass. A recipe that wants one sets it itself, so clearing only
# restores the gate set the justfile names. What was cleared is printed
# and recorded (`cleared_env`), so a run from a narrowed shell says so.
# scripts/check_ci_env.sh (`just static`) holds the lists to every
# variable a script, the justfile or a test reads with a default: a new
# knob is cleared here, or kept with its reason, or the check is red.
#
# **And the tools' own** (M96/T96.8, R-j-gates-2): T95.13's lists named
# the knobs this repository's code reads, and the interpreters and tools
# the gates run on read their own. PYTHONOPTIMIZE=1 strips every Python
# `assert`, the verdict of 137 drive asserts (the shadow oracle's whole
# one among them); NEXTEST_RETRIES turns a failure into a pass and
# NEXTEST_NO_TESTS=pass undoes the refusal of a nextest line that ran
# nothing; CARGO_TARGET_<triple>_RUNNER=true runs every test binary as
# `true`; RUSTC_WRAPPER replaces the compiler. So the PYTHON, NEXTEST_ and
# CARGO_TARGET_ families are cleared whole, with the compiler's names.
# `ci.sh --print-env` prints what survives the clearing and exits before
# anything else; check_ci_env.sh runs it with each of those set.
#
# Logs: target/ci/logs/<sha>/<step>.log in the invoking checkout.
set -uo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
# T96.8 (R-j-gates-3): which driver this is, before anything else.
driver=$(git hash-object scripts/ci.sh)

# --- 0. inherited variables that narrow a gate (T95.13) -----------------------
# One entry per line: scripts/check_ci_env.sh reads these three arrays.
CLEAR_PREFIXES=(
    FULGURITE_
    CONSUMERS_
    COMPARE_
    MOBILE_
    WRAPPER_TABLES_
    HOT_WINDOW_
    SHADER_DRIVE_
    LIVE_GATE_
    K64_6_
    VELLO_
    GPU_COSTS_
    STAGE_
    BESIDE_
    CARGO_PROFILE_
    CARGO_BUILD_
    CARGO_TARGET_
    NEXTEST_
    PYTHON
)
CLEAR_NAMES=(
    SELFTEST_ONLY
    SELFTEST_CI_STEPS
    SELFTEST_CI_LOGS
    SELFTEST_READS
    SELFTEST_CACHE
    SELFTEST_CACHE_REV
    SELFTEST_CACHE_FP
    SELFTEST_UNITS
    FULGURITE_LIVE_LANES
    CI_STEP
    TWO_WINDOWS_SAME
    DRIVER_TWINS_BOUND
    MINIMAL_SIZE_BY_CRATE
    SHELL_DEBUG_ASSERTIONS_CONFIG
    FITTED_MIN
    HIDDEN_MIN
    LIVE_LOGS
    STEP_TIMEOUT
    SETTLE
    BOOT_TIMEOUT
    INSTANCE_RACE_CHILD
    GRID_LOOP
    GPU_COSTS_BLITS
    BENCH_N
    BENCH_ONLY
    CRIT_ARGS
    ITERS
    NS
    RUNS
    RUNS_FOREIGN
    SAMPLES
    SMOKE_N
    SIB
    DIAG
    FW_ROW
    LUMEN_OBS
    LUMEN_ROOT
    MEASURE_ON_CARD
    NVIDIA_SMI
    FF_ADB
    RUSTFLAGS
    RUSTDOCFLAGS
    CARGO_ENCODED_RUSTFLAGS
    RUSTUP_TOOLCHAIN
    RUSTC
    RUSTDOC
    RUSTC_WRAPPER
    RUSTC_WORKSPACE_WRAPPER
    CARGO_ENCODED_RUSTDOCFLAGS
)
# Kept, and recorded: what this run was told.
CLEAR_KEEP=(
    FULGURITE_ALLOW_SKIP
    FULGURITE_LIVE_PORT_RANGE
    CI_STEP_TIMEOUT
)
cleared=()
while IFS= read -r v; do
    printf '%s\n' "${CLEAR_KEEP[@]}" | grep -qxF -- "$v" && continue
    hit=0
    printf '%s\n' "${CLEAR_NAMES[@]}" | grep -qxF -- "$v" && hit=1
    for p in "${CLEAR_PREFIXES[@]}"; do [[ $v == "$p"* ]] && hit=1; done
    [ "$hit" = 1 ] || continue
    cleared+=("$v=${!v}")
    unset "$v"
done < <(compgen -e)
# T96.8: what survives the clearing, for scripts/check_ci_env.sh.
if [ "${1:-}" = --print-env ]; then
    compgen -e
    exit 0
fi

# Steps that `check` does not reach, and why each is ci-only:
#   test-crates     nine feature graphs, one per library (M43/T43.6, §2.3)
#   deny            advisories against deny.toml's accepted list (T43.12)
#   selftest-slow   const-budget's plants, each built three times (T43.0)
#   selftest-live   M42's live plants; windows (M42/T42.0)
#   adversary-plant M42/T42.7's planted weakness is still one; windows
#   miri-reload     M49/T49.3: the reload crate's raw pointers under miri
CI_ONLY=(test-crates deny selftest-slow selftest-live adversary-plant miri-reload)

only=""; fail_fast=0; sha_arg=""; measure=0; reuse=1
while [ "$#" -gt 0 ]; do
    case $1 in
        --only) only=$2; shift 2 ;;
        --only=*) only=${1#--only=}; shift ;;
        --fail-fast) fail_fast=1; shift ;;
        # M103/T103.0: record each step's reads (scripts/ci_reads.py) and
        # its cargo build and run seconds (scripts/ci_cargo_shim.sh). A
        # measurement: it changes no step's verdict, and the record says
        # the run was measured.
        --measure) measure=1; reuse=0; shift ;;
        # M103/T103.9: run every step; reuse nothing from an earlier record.
        # A milestone close cites a run that reused nothing (`ci-verify --close`).
        --no-reuse) reuse=0; shift ;;
        -*) echo "ci: unknown option $1" >&2; exit 2 ;;
        *) sha_arg=$1; shift ;;
    esac
done
sha=$(git rev-parse --verify "${sha_arg:-HEAD}^{commit}") || { echo "ci: no such commit: ${sha_arg:-HEAD}" >&2; exit 2; }
short=${sha:0:12}

base="$ROOT/target/ci"
WT="$base/wt"
LOGS="$base/logs/$sha"
mkdir -p "$base"
exec 9>"$base/lock"
if ! flock -n 9; then echo "ci: another run holds $base/lock -- waiting"; flock 9; fi

if [ -z "$sha_arg" ] && [ -n "$(git status --porcelain)" ]; then
    echo "ci: NOTE the working tree has uncommitted changes; they are NOT in this run, which tests $short"
fi

# --- 1. the worktree ---------------------------------------------------------
if [ -e "$WT/.git" ]; then
    git -C "$WT" checkout -q --detach -f "$sha" || { echo "ci: could not check out $short in $WT" >&2; exit 2; }
else
    rm -rf "$WT"
    git worktree prune
    git worktree add -q --detach "$WT" "$sha" || { echo "ci: could not create $WT" >&2; exit 2; }
fi
git -C "$WT" clean -ffdxq -e target
git -C "$WT" reset -q --hard "$sha"
if [ -n "$(git -C "$WT" status --porcelain)" ]; then
    echo "ci: $WT is not clean at $short before the run:" >&2
    git -C "$WT" status --porcelain >&2
    exit 2
fi
rm -rf "$LOGS"; mkdir -p "$LOGS"

# --- 2. the steps ---------------------------------------------------------------
cd "$WT"
unset CARGO_TARGET_DIR
mapfile -t CHECK_STEPS < <(just --dump --dump-format json | python3 -c '
import json, sys
r = json.load(sys.stdin)["recipes"]
seen, out = set(), []
def visit(n):
    for d in r[n]["dependencies"]:
        if d["recipe"] not in seen:
            seen.add(d["recipe"]); visit(d["recipe"])
    if r[n]["body"]:
        out.append(n)
visit("check")
print("\n".join(out))
') || { echo "ci: could not read the justfile at $short" >&2; exit 2; }
[ "${#CHECK_STEPS[@]}" -gt 0 ] || { echo "ci: the justfile at $short has no check closure" >&2; exit 2; }

steps=(probe "${CHECK_STEPS[@]}" "${CI_ONLY[@]}")
if [ -n "$only" ]; then
    IFS=, read -r -a want <<<"$only"
    for w in "${want[@]}"; do
        printf '%s\n' "${steps[@]}" | grep -qx -- "$w" || { echo "ci: --only $w: not a step (steps: ${steps[*]})" >&2; exit 2; }
    done
    steps=("${want[@]}")
fi

echo "ci $short: ${#steps[@]} steps in $WT${only:+ (--only $only)}"
echo "ci: DISPLAY=${DISPLAY:-<unset>} FULGURITE_LIVE_PORT_RANGE=${FULGURITE_LIVE_PORT_RANGE:-<unset>} FULGURITE_ALLOW_SKIP=${FULGURITE_ALLOW_SKIP:-<unset>}"
if [ "${#cleared[@]}" -gt 0 ]; then
    echo "ci: cleared ${#cleared[@]} inherited variable(s) that narrow gates (T95.13): ${cleared[*]}"
else
    echo "ci: cleared 0 inherited variables that narrow gates"
fi
printf '%s\n' "${cleared[@]}" > "$LOGS/cleared-env.txt"
measure_note=""
switch_step() {
    [ -z "$measure_note" ] || return 0
    timeout 60 bash -c 'echo "$1" > "$2/ctl" && read -r _ < "$2/ack"' _ "$1" "$LOGS/reads" \
        || { measure_note="the read recorder stopped answering at $1"; echo "ci: $measure_note" >&2; }
}
# M103/T103.7: every run records each step's reads (the driver's own
# recorder, so an older commit under test needs none); they become the
# step's key in the record, which the cache (scripts/ci_cache.py) compares.
mkdir -p "$LOGS/reads"
python3 "$ROOT/scripts/ci_reads.py" "$WT" "$LOGS/reads" & reads_pid=$!
for _ in $(seq 100); do [ -p "$LOGS/reads/ack" ] && break; sleep 0.1; done
[ -p "$LOGS/reads/ack" ] || { echo "ci: the read recorder did not start" >&2; exit 2; }
# T103.11: each selftest baseline's and plant's reads in its copy, keyed per unit.
export SELFTEST_READS="$LOGS/reads-selftest" SELFTEST_UNITS="$LOGS/units"
mkdir -p "$SELFTEST_UNITS"
if [ "$measure" = 1 ]; then
    [ -f scripts/ci_cargo_shim.sh ] || { echo "ci: --measure: $short has no scripts/ci_cargo_shim.sh" >&2; exit 2; }
    mkdir -p "$LOGS/shim"
    ln -sf "$WT/scripts/ci_cargo_shim.sh" "$LOGS/shim/cargo"
    CI_REAL_CARGO=$(command -v cargo); export CI_REAL_CARGO
    export CI_CARGO_LOG="$LOGS/cargo.tsv"
    : > "$CI_CARGO_LOG"
    export PATH="$LOGS/shim:$PATH"
    echo "ci: --measure: reads in $LOGS/reads (and per plant in $SELFTEST_READS), cargo times in $CI_CARGO_LOG"
fi
t_all=$(date +%s)
: > "$LOGS/steps.tsv"
# M103/T103.3: the selftest runner skips a baseline that repeats a step
# this run passed (scripts/selftest/passed_steps.py).
export SELFTEST_CI_STEPS="$LOGS/steps.tsv" SELFTEST_CI_LOGS="$LOGS"
# M103/T103.4: `live` in four lanes, each on a Xephyr nested in this
# DISPLAY (Q3), scripts/live.sh.
export FULGURITE_LIVE_LANES=4
# M103/T103.9: the justfile dependencies of each step, among the steps: a
# step that runs after one of its dependencies was reused runs that
# dependency again first, in its own slot (`book` links what `book-deps`
# left in target/, and target/ may hold a later commit's build).
declare -A step_deps=()
while IFS=$'\t' read -r k v; do step_deps[$k]=$v; done < <(just --dump --dump-format json | python3 -c '
import json, sys
r = json.load(sys.stdin)["recipes"]
def clo(n, seen):
    for d in r[n]["dependencies"]:
        if d["recipe"] not in seen:
            seen.append(d["recipe"]); clo(d["recipe"], seen)
    return seen
for n in r:
    c = [d for d in clo(n, []) if r[d]["body"]]
    if c: print(n + "\t" + " ".join(c))
')
declare -A reused_now=()
if [ "$reuse" = 1 ]; then
    echo "ci: reuse on: a step whose key matches a green record's is not run (--no-reuse runs all)"
else
    echo "ci: reuse off$([ "$measure" = 1 ] && echo ' (--measure)')"
fi
: > "$LOGS/cache.txt"
nfail=0; nskip=0; nreused=0
for s in "${steps[@]}"; do
    log="$LOGS/$s.log"
    skips="$LOGS/$s.skips"
    rm -f "$skips"
    export FULGURITE_SKIP_RECORD="$skips"
    export CI_STEP="$s"
    if [ "$reuse" = 1 ] && [ "$s" != probe ] && [ -s "$LOGS/fingerprint.json" ]; then
        echo "== $s" >> "$LOGS/cache.txt"
        if hit=$(python3 "$ROOT/scripts/ci_cache.py" lookup-step "$s" "$WT" "$sha" "$LOGS/fingerprint.json" "$base" "$LOGS" 2>>"$LOGS/cache.txt"); then
            reused_now[$s]=1; nreused=$((nreused + 1))
            printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$s" pass 0 0 "" "$hit" >> "$LOGS/steps.tsv"
            echo "ci: $s: reused -- $hit"
            continue
        fi
    fi
    switch_step "$s"
    t0=$(date +%s)
    pre=""
    for d in ${step_deps[$s]:-}; do [ -n "${reused_now[$d]:-}" ] && pre="$pre $d"; done
    if [ -n "$pre" ]; then
        echo "ci: $s: its dependencies$pre were reused; running them first" | tee "$log"
        for d in $pre; do
            timeout --kill-after=30 "${CI_STEP_TIMEOUT:-3600}" just --no-deps "$d" >>"$log" 2>&1 </dev/null \
                || echo "ci: $s: dependency $d failed again" >> "$log"
        done
    else
        : > "$log"
    fi
    if [ "$s" = probe ]; then
        probe=./scripts/probe.sh; [ -x "$probe" ] || probe="$ROOT/scripts/probe.sh"
        "$probe" thumb qemu miri xclip nextest >>"$log" 2>&1 </dev/null
    else
        # Not --foreground: timeout leads its own process group and
        # signals all of it, so a test binary under cargo under just dies
        # too, not only `just`.
        timeout --kill-after=30 "${CI_STEP_TIMEOUT:-3600}" just --no-deps "$s" >>"$log" 2>&1 </dev/null
    fi
    rc=$?
    if [ "$rc" = 124 ] || [ "$rc" = 137 ]; then
        echo "ci: $s: timed out after ${CI_STEP_TIMEOUT:-3600} s (CI_STEP_TIMEOUT)" >> "$log"
    fi
    secs=$(( $(date +%s) - t0 ))
    last=$(grep -v '^[[:space:]]*$' "$log" | tail -1 | cut -c1-140)
    case $rc in
        0)  st=pass ;;
        77) st=skip; nskip=$((nskip + 1)) ;;
        *)  st=fail; nfail=$((nfail + 1)) ;;
    esac
    # An ACCEPTED skip exits 0: scripts/requirement.sh wrote what it
    # skipped to the step's record. Counted as a skip, so the record cannot
    # call a run green that did not run everything (found when the first
    # FULGURITE_ALLOW_SKIP=1 run recorded a display-less `live` as a pass;
    # and again by R-h-gates-2, when two steps that dropped the font
    # requirement printed no marker and were recorded as passes).
    why=""
    [ -s "$skips" ] && why=$(sort -u "$skips" | paste -sd'|' -)
    if [ "$st" = pass ] && [ -n "$why" ]; then
        st=skip; nskip=$((nskip + 1))
    fi
    printf '%s\t%s\t%s\t%s\t%s\n' "$s" "$st" "$rc" "$secs" "$why" >> "$LOGS/steps.tsv"
    if [ "$s" = probe ]; then
        # T103.8: what a step depends on outside the tree, in every key.
        python3 "$ROOT/scripts/ci_cache.py" fingerprint "$log" "$LOGS/cleared-env.txt" "$driver" > "$LOGS/fingerprint.json" \
            || { echo "ci: the fingerprint failed: nothing is reused or keyed" >&2; : > "$LOGS/fingerprint.json"; }
        export SELFTEST_CACHE="$base" SELFTEST_CACHE_REV="$sha" SELFTEST_CACHE_FP="$LOGS/fingerprint.json"
        [ "$reuse" = 1 ] || export SELFTEST_CACHE=""
    fi
    case $st in
        pass) echo "ci: $s: pass (${secs} s)" ;;
        skip) echo "ci: $s: skip(exit $rc) (${secs} s) -- ${why:-$last}" ;;
        fail) echo "ci: $s: FAIL (exit $rc, ${secs} s) -- $last (log $log)" ;;
    esac
    if [ "$st" != pass ] && [ "$fail_fast" = 1 ]; then
        { [ "$st" = fail ] || [ "${FULGURITE_ALLOW_SKIP:-}" != 1 ]; } && break
    fi
done
total=$(( $(date +%s) - t_all ))
switch_step .end
[ -n "$measure_note" ] && kill "$reads_pid" 2>/dev/null
wait "$reads_pid" 2>/dev/null
if [ "$measure" = 1 ]; then
    for t in "$WT"/target/selftest/logs/*/times.tsv; do
        [ -f "$t" ] && cp "$t" "$LOGS/selftest-$(basename "$(dirname "$t")")-times.tsv"
    done
    printf '%s\n' "${measure_note:-complete}" > "$LOGS/measure.txt"
fi

# --- 3. rule 5: the tree is left clean ------------------------------------------
changes=$(git -C "$WT" status --porcelain)
if [ -n "$changes" ]; then
    echo "ci: tree changed during the run: $(printf '%s\n' "$changes" | awk '{print $2}' | paste -sd' ' -)"
    printf '%s\n' "$changes" > "$LOGS/tree-changes.txt"
fi

# --- 4. the record ------------------------------------------------------------------
cd "$ROOT"
record="$base/$sha.json"
# A partial run never replaces, or passes for, a full one.
[ -z "$only" ] || record="$base/$sha.only.json"
driver_end=$(git hash-object scripts/ci.sh)
if [ "$driver_end" != "$driver" ]; then
    echo "ci: scripts/ci.sh changed during the run ($driver -> $driver_end): the record is not green" >&2
fi
python3 - "$record" "$sha" "$LOGS" "$total" "$only" "$driver" "$driver_end" "$measure" "$ROOT" "$WT" "$base" "$reuse" "$measure_note" <<'PY'
import json, os, shutil, socket, sys, time
out, sha, logs, total, only, driver, driver_end, measure, root, wt, base, reuse, note = sys.argv[1:]
sys.path.insert(0, os.path.join(root, "scripts"))
import ci_cache
steps = []
for line in open(os.path.join(logs, "steps.tsv")):
    f = line.rstrip("\n").split("\t")
    name, status, code, secs, why = f[:5]
    e = {"name": name, "status": status, "exit": int(code), "seconds": int(secs),
         "skips": why.split("|") if why else []}
    if len(f) > 5 and f[5]:
        e["reused"] = json.loads(f[5])
    steps.append(e)
# T103.7: each step that ran and passed gets its key and its log's hash;
# T103.11: each selftest tier its units'. A reused step carries no key, so
# it is never the source of a later reuse. A recorder that stopped keys nothing.
fpp = os.path.join(logs, "fingerprint.json")
fp = json.load(open(fpp)) if os.path.exists(fpp) and os.path.getsize(fpp) else None
tree = ci_cache.Tree(wt, sha) if fp and not note else None
TIERS = {v: k for k, v in ci_cache.TIER_STEP.items()}
for e in steps:
    if tree is None or e.get("reused") or e["status"] != "pass" or e["name"] == "probe":
        continue
    rd = os.path.join(logs, "reads", e["name"] + ".reads")
    if not os.path.exists(rd):
        continue
    e["key"] = ci_cache.make_key(*ci_cache.load_reads(rd), tree, fp["hash"])
    e["log_sha256"] = ci_cache.store(base, os.path.join(logs, e["name"] + ".log"))
    tier = TIERS.get(e["name"])
    ut = os.path.join(logs, "units", tier + ".tsv") if tier else ""
    if not tier or not os.path.exists(ut):
        continue
    units = []
    for line in open(ut):
        unit, kind, what, outcome, src, outf = line.rstrip("\n").split("\t")
        u = {"unit": unit, "kind": kind, "what": what, "outcome": outcome}
        if src:
            u["reused"] = {"from": src}
        else:
            urd = os.path.join(logs, "reads-selftest", tier, unit + ".reads")
            if outcome == "ok" and os.path.exists(urd):
                files, dirs, complete = ci_cache.load_reads(urd)
                u["key"] = ci_cache.make_key(files, dirs, complete, tree, fp["hash"])
            if kind == "baseline" and outf and os.path.exists(outf):
                u["out_sha256"] = ci_cache.store(base, outf)
        units.append(u)
    e["units"] = units
probe = os.path.join(logs, "probe.log")
caps = [l.strip() for l in open(probe)] if os.path.exists(probe) else []
ce = os.path.join(logs, "cleared-env.txt")
cleared = [l.rstrip("\n") for l in open(ce) if l.strip()] if os.path.exists(ce) else []
tc = os.path.join(logs, "tree-changes.txt")
changes = [l.rstrip("\n") for l in open(tc)] if os.path.exists(tc) else []
allow = os.environ.get("FULGURITE_ALLOW_SKIP") == "1"
failed = [s["name"] for s in steps if s["status"] == "fail"]
skipped = [s["name"] for s in steps if s["status"] == "skip"]
green = not failed and not changes and (allow or not skipped) and driver == driver_end
rec = {
    "sha": sha, "date": time.strftime("%Y-%m-%dT%H:%M:%S%z"), "host": socket.gethostname(),
    "only": only.split(",") if only else None, "allow_skip": allow,
    "display": os.environ.get("DISPLAY"), "port_range": os.environ.get("FULGURITE_LIVE_PORT_RANGE"),
    "cleared_env": cleared, "capabilities": caps, "steps": steps, "failed": failed, "skipped": skipped,
    "tree_clean": not changes, "tree_changes": changes, "seconds": int(total), "green": green,
    "driver": driver, "driver_changed": driver != driver_end,
    "measured": measure == "1",
    "reuse": reuse == "1", "reused": [s["name"] for s in steps if s.get("reused")],
    "fingerprint": fp,
}
rec["hash"] = ci_cache.record_hash(rec)
json.dump(rec, open(out, "w"), indent=1)
# The cache's candidates: every run's record, kept apart (a second run at a
# commit replaces <sha>.json, and the record whose steps ran would be lost).
os.makedirs(os.path.join(base, "runs"), exist_ok=True)
shutil.copyfile(out, os.path.join(base, "runs", f"{sha}.{time.strftime('%Y%m%dT%H%M%S')}.{os.getpid()}.json"))
PY
nsteps=${#steps[@]}
[ -z "$only" ] || nsteps="$nsteps (--only)"
echo "ci: record $record, ${total} s"
echo "ci $short: $nsteps steps, $nfail failed, $nskip skipped, $nreused reused, tree $([ -z "$changes" ] && echo clean || echo CHANGED)${FULGURITE_ALLOW_SKIP:+ (FULGURITE_ALLOW_SKIP=$FULGURITE_ALLOW_SKIP)}"
[ "$nfail" -eq 0 ] && [ -z "$changes" ] && [ "$driver_end" = "$driver" ] || exit 1
if [ "$nskip" -gt 0 ] && [ "${FULGURITE_ALLOW_SKIP:-}" != 1 ]; then
    echo "ci: $nskip skipped -- a skip is not a pass; FULGURITE_ALLOW_SKIP=1 accepts it (and the record says so)" >&2
    exit 1
fi
exit 0
