#!/usr/bin/env bash
# The self-test harness for every refusal (M43, docs/plan-gate-hygiene.md §2.4).
#
#   scripts/selftest/run.sh static      the no-compile checks   (just selftest)
#   scripts/selftest/run.sh build       cargo check/build/test  (just selftest-build)
#   scripts/selftest/run.sh slow        const-budget reruns     (just selftest-slow)
#   SELFTEST_ONLY=<name> ... run.sh T   one plant (and its check's baseline)
#   scripts/selftest/run.sh --plants DIR NAME   the plants in DIR, logged as
#                                       NAME (the runner's own self-test,
#                                       scripts/selftest/runner_selftest.sh)
#
# WHY. A check that refuses something is only known to work if the thing it
# refuses has been planted and the check went red *by name*. M38 showed most
# of this repository's drift checks failing once, in scratch commits nothing
# re-runs (docs/results-deep-review.md §4). A plant here lives in the
# repository, so it re-runs.
#
# HOW. The harness keeps one scratch copy of the working tree at
# `target/selftest/wt` (tracked files plus untracked, unignored ones -- so
# an uncommitted change is what is tested, not HEAD). The copy is its own
# throwaway git repository, reset between plants; its `target/` survives,
# so the build tier stays warm between runs.
#
#   1. BASELINE, the accepting direction. Every distinct check named by a
#      plant of the tier runs on the UNMODIFIED copy and must be green. It
#      prints `baseline: N checks green`. A tightened check that now refuses
#      the real tree fails here, before any plant runs.
#   2. PLANTS. Each file in `plants/<tier>/*.sh` is sourced in a subshell,
#      in the copy's root. It sets:
#        CHECK   the gate, a shell command (run with `bash -c`);
#        EXPECT  an extended regex its red output must match (by name);
#        plant() the edit. It must FAIL when the edit did not apply -- use
#                the helpers in lib.sh, which check that their edit took;
#      and optionally:
#        applied()   a further check that the edit had the intended effect
#                    (rule 2: a plant must prove it applied);
#        run_check() how to run CHECK under the plant, when that differs from
#                    the baseline -- an environment "mode" (a fake `nm` first
#                    on PATH, an adapter hidden, fonts hidden). Default:
#                    `bash -c "$CHECK"`.
#
# Five outcomes per plant, the last four failures:
#
#   plant X: red as expected -- <the matching line>
#   plant X: stayed green -- expected red
#   plant X: edit did not apply
#   plant X: red, but not by name -- expected /EXPECT/
#   plant X: EXPECT matches the green output -- <the green line>
#
# The fourth matters as much as the second: a check that dies on a missing
# file is red, and proves nothing about the thing it was meant to refuse.
# The fifth (M99/T99.24, R-n-gates-4) is checked before the plant runs: an
# EXPECT that a line of the check's GREEN output already matches cannot
# tell the red the plant meant from any other red that prints that line
# (`locks-stale`'s `benches-competitive` matched `lock ok:
# benches-competitive`). The green output is the baseline's, after its
# `$ <command>` line; a plant with run_check() is matched against its own
# unplanted run in that mode, or, where that mode is red unplanted (the
# mode is the plant: fonts or the adapter hidden), against the baseline's,
# which it says. The `live` tier (scripts/selftest/live.sh) is not run
# here and not checked.
#
# Logs: target/selftest/logs/<tier>/<plant>.log (and baseline-<n>.log).
set -uo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
if [ "${1:-}" = "--plants" ]; then
    PLANTS="$(cd "${2:?usage: run.sh --plants DIR NAME}" && pwd)"
    tier="${3:?usage: run.sh --plants DIR NAME}"
else
    tier="${1:?usage: run.sh static|build|slow}"
    PLANTS="$ROOT/scripts/selftest/plants/$tier"
fi
[ -d "$PLANTS" ] || { echo "selftest: no tier '$tier' ($PLANTS)" >&2; exit 2; }

base="$ROOT/target/selftest"
WT="$base/wt"
LOGS="$base/logs/$tier"
mkdir -p "$WT" "$LOGS"
exec 9>"$base/lock"
flock 9

t0=$(date +%s)

# --- sync the copy ----------------------------------------------------------
#
# NOT `rsync -a`: that preserves the source's mtimes, and a file untouched
# for days is older than the artifacts a previous PLANT built from its
# edited copy -- so cargo called the planted build fresh and the next
# baseline ran against it (found when the slow tier's baseline came back
# red with the quadratic plant's error in it). Only files whose content
# differs are written, and they get the current time; files that match
# keep the copy's mtimes, so the build tier stays warm.
cd "$ROOT"
git ls-files -co --exclude-standard -z | sort -z > "$base/want"
if [ -d "$WT/.git" ]; then
    ( cd "$WT" && git ls-files -co --exclude-standard -z ) | sort -z > "$base/have"
    comm -z -13 "$base/want" "$base/have" | ( cd "$WT" && xargs -0 -r rm -f -- )
fi
rsync -rlpD --checksum --from0 --files-from="$base/want" --ignore-missing-args ./ "$WT/"
cd "$WT"
if [ ! -d .git ]; then
    git init -q
    git config user.email selftest@localhost
    git config user.name selftest
fi
git add -A >/dev/null 2>&1
git commit -q --allow-empty -m "selftest base" >/dev/null
BASE_SHA=$(git rev-parse HEAD)
reset_copy() {
    git reset -q --hard "$BASE_SHA"
    git clean -fdq          # not -x: the copy's target/ is ignored and kept
    # A plant may make branches (default-crates-leak-in-parent puts `main`
    # at the base); none may outlive it, or the next baseline would read it.
    git for-each-ref --format='%(refname:short)' refs/heads \
        | grep -vxF "$(git branch --show-current)" | xargs -r git branch -q -D
}

# --- collect plants -----------------------------------------------------------
mapfile -t files < <(ls "$PLANTS"/*.sh 2>/dev/null | sort)
if [ -n "${SELFTEST_ONLY:-}" ]; then
    mapfile -t files < <(printf '%s\n' "${files[@]}" | grep -E "/${SELFTEST_ONLY}\.sh$")
fi
[ "${#files[@]}" -gt 0 ] || { echo "selftest $tier: no plants" >&2; exit 2; }

declare -a checks=()
declare -A green_out=()   # check -> its baseline's green output (a file)
for f in "${files[@]}"; do
    c=$( CHECK=""; source "$f"; printf '%s' "$CHECK" )
    [ -n "$c" ] || { echo "selftest: $f sets no CHECK" >&2; exit 2; }
    # A loop, not `printf | grep -q`: under pipefail a reader that exits on
    # its first match can leave the writer a SIGPIPE, and the pipeline then
    # reads as "not listed" (R-k-close-15).
    seen=0; for k in "${checks[@]}"; do [ "$k" = "$c" ] && seen=1; done
    [ "$seen" -eq 1 ] || checks+=("$c")
done

# Each baseline's and plant's seconds, beside the logs (M103/T103.0): a
# measurement for docs/plan-ci-time-m103.md, which nothing judges.
times="$LOGS/times.tsv"
: > "$times"
stamp() { date +%s.%N; }
lap() { LC_ALL=C awk -v a="$1" -v b="$(stamp)" 'BEGIN{printf "%.2f", b-a}'; }

# Each baseline's and plant's reads in the copy (M103/T103.14): with
# SELFTEST_READS=DIR (`just ci --measure` sets it), scripts/ci_reads.py
# watches the copy, less its target/ and .git/, and writes
# DIR/<tier>/<unit>.reads per baseline (`baseline-<n>`) and plant
# (`plant-<file>`); DIR/<tier>/units.tsv names each unit's check or plant.
# The copy's paths are the tree's, so a read here is a tree path. Resets
# between units are `_reset`'s, no unit's. A measurement, which nothing
# judges; the plan's T103.14 note says what inotify cannot see.
reads_dir=""
unit() { :; }
if [ -n "${SELFTEST_READS:-}" ]; then
    reads_dir="$SELFTEST_READS/$tier"
    # Files the sync just wrote are "racily clean" to git (mtime not older
    # than the index), so every `git reset` in reset_copy re-reads them,
    # and each unit would record the commit's own changes. An index written
    # in a later second makes them clean: wait for the clock, not a time.
    while [ "$(date +%s)" -le "$(stat -c %Y .git/index)" ]; do sleep 0.1; done
    git update-index -q --really-refresh >/dev/null 2>&1
    mkdir -p "$reads_dir"
    rm -f "$reads_dir"/*.reads   # a unit named again adds to its file
    : > "$reads_dir/units.tsv"
    python3 "$ROOT/scripts/ci_reads.py" "$WT" "$reads_dir" & reads_pid=$!
    for _ in $(seq 100); do [ -p "$reads_dir/ack" ] && break; sleep 0.1; done
    [ -p "$reads_dir/ack" ] || { echo "selftest: the read recorder did not start" >&2; exit 2; }
    unit() {
        [ -n "$reads_dir" ] || return 0
        [ $# -lt 2 ] || printf '%s\t%s\n' "$1" "$2" >> "$reads_dir/units.tsv"
        timeout 60 bash -c 'echo "$1" > "$2/ctl" && read -r _ < "$2/ack"' _ "$1" "$reads_dir" \
            || { echo "selftest: the read recorder stopped answering at $1" >&2; reads_dir=""; }
    }
    trap 'unit .end; kill "$reads_pid" 2>/dev/null; wait "$reads_pid" 2>/dev/null' EXIT
fi

# Each unit's outcome for the record (M103/T103.11): with SELFTEST_UNITS=DIR
# (`just ci` sets it), one line per baseline and plant in DIR/<tier>.tsv:
#   unit  kind  what  ok|bad  <sha it was reused from, or empty>  <green output>
# and with SELFTEST_CACHE (the CI base, unset under --no-reuse) the cache
# (scripts/ci_cache.py lookup-units) is asked once which units' keys match a
# green record's: a hit is not run. A plant is reused only beside its
# check's reused baseline, whose green output rule 17 matched it against.
units_out=""
if [ -n "${SELFTEST_UNITS:-}" ]; then
    units_out="$SELFTEST_UNITS/$tier.tsv"
    : > "$units_out"
fi
record_unit() { [ -z "$units_out" ] || printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$@" >> "$units_out"; }
declare -A cache_hit=()
if [ -n "${SELFTEST_CACHE:-}" ] && [ -n "${SELFTEST_CACHE_REV:-}" ] && [ -s "${SELFTEST_CACHE_FP:-}" ]; then
    asks=()
    i=0; for c in "${checks[@]}"; do i=$((i + 1)); asks+=("baseline-$i"$'\t'"$c"); done
    for f in "${files[@]}"; do asks+=("plant-$(basename "$f" .sh)"$'\t'"$tier/$(basename "$f" .sh)"); done
    mapfile -t answers < <(printf '%s\n' "${asks[@]}" \
        | python3 "$ROOT/scripts/ci_cache.py" lookup-units "$tier" "$ROOT" "$SELFTEST_CACHE_REV" "$SELFTEST_CACHE_FP" "$SELFTEST_CACHE" 2>"$LOGS/cache.txt") \
        || { echo "selftest: the cache lookup failed (see $LOGS/cache.txt); running everything" >&2; answers=(); }
    if [ "${#answers[@]}" -eq "${#asks[@]}" ]; then
        for i in "${!asks[@]}"; do
            [ "${answers[$i]}" = - ] || cache_hit["${asks[$i]%%$'\t'*}"]="${answers[$i]#hit$'\t'}"
        done
    fi
    echo "selftest $tier: the cache matched ${#cache_hit[@]} of ${#asks[@]} units"
fi

# --- 1. baseline: every check green on the unmodified copy ------------------
#
# Inside `just ci` (M103/T103.3), a baseline that repeats a step this run
# already passed is not run again: `scripts/ci.sh` hands over its
# `steps.tsv` and logs (SELFTEST_CI_STEPS, SELFTEST_CI_LOGS; both cleared
# from what the run inherits, so only ci.sh sets them), and
# `passed_steps.py` says which checks are exactly such a step -- `just S`,
# or S's one-line body -- by argument list. The step ran on the same tree
# (the copy is the CI worktree's files), and its log, less the command
# line `just` echoes, stands as the green output rule 17 matches against.
# Known limit: the copy is a one-commit repository, the worktree is not; a
# check that reads history could differ, and such a check is a step's
# exact body only if a step runs it bare.
declare -A reused=() from_cache=()
if [ -n "${SELFTEST_CI_STEPS:-}" ] && [ -n "${SELFTEST_CI_LOGS:-}" ]; then
    mapfile -t hits < <(printf '%s\0' "${checks[@]}" \
        | python3 "$ROOT/scripts/selftest/passed_steps.py" "$WT/justfile" "$SELFTEST_CI_STEPS" "$SELFTEST_CI_LOGS") \
        || { echo "selftest: passed_steps.py failed" >&2; exit 2; }
    [ "${#hits[@]}" -eq "${#checks[@]}" ] || { echo "selftest: passed_steps.py answered ${#hits[@]} of ${#checks[@]} checks" >&2; exit 2; }
    for i in "${!checks[@]}"; do
        [ "${hits[$i]}" = - ] || reused["${checks[$i]}"]="${hits[$i]}"
    done
fi
nb=0; bad=0; nreused=0; ncached=0
for c in "${checks[@]}"; do
    nb=$((nb + 1))
    if [ -n "${cache_hit[baseline-$nb]:-}" ]; then
        src=${cache_hit[baseline-$nb]%%$'\t'*}; out=${cache_hit[baseline-$nb]#*$'\t'}
        cp "$out" "$LOGS/baseline-$nb.out"
        green_out["$c"]="$LOGS/baseline-$nb.out"
        from_cache["$c"]=1
        ncached=$((ncached + 1))
        printf 'baseline-cached\t%s\t0.00\n' "$c" >> "$times"
        record_unit "baseline-$nb" baseline "$c" ok "$src" ""
        echo "baseline: green  $c   (reused: its key matches ${src:0:12}'s)"
        continue
    fi
    if [ -n "${reused[$c]:-}" ]; then
        step=${reused[$c]%%$'\t'*}; slog=${reused[$c]#*$'\t'}
        # The command line(s) `just` echoed are not the check's output.
        awk -v c="$c" '{ l = $0; gsub(/^[ \t]+|[ \t]+$/, "", l) } l != c' "$slog" > "$LOGS/baseline-$nb.out"
        green_out["$c"]="$LOGS/baseline-$nb.out"
        nreused=$((nreused + 1))
        printf 'baseline-reused\t%s\t0.00\n' "$c" >> "$times"
        record_unit "baseline-$nb" baseline "$c" ok "step:$step" ""
        echo "baseline: green  $c   (step $step passed in this run, $slog)"
        continue
    fi
    unit _reset
    reset_copy
    unit "baseline-$nb" "$c"
    log="$LOGS/baseline-$nb.log"
    printf '$ %s\n' "$c" > "$log"
    tb=$(stamp)
    bash -c "$c" >>"$log" 2>&1
    rc=$?
    printf 'baseline\t%s\t%s\n' "$c" "$(lap "$tb")" >> "$times"
    if [ "$rc" -eq 0 ]; then
        echo "baseline: green  $c"
        tail -n +2 "$log" > "$LOGS/baseline-$nb.out"
        green_out["$c"]="$LOGS/baseline-$nb.out"
        record_unit "baseline-$nb" baseline "$c" ok "" "$LOGS/baseline-$nb.out"
    else
        record_unit "baseline-$nb" baseline "$c" bad "" ""
        echo "baseline: RED    $c   (exit $rc, log $log)"
        tail -5 "$log" | sed 's/^/    | /'
        bad=$((bad + 1))
    fi
done
if [ "$bad" -eq 0 ]; then
    echo "baseline: $nb checks green ($nreused of them steps this run passed, $ncached reused by key)"
else
    echo "baseline: $bad of $nb checks RED on the unmodified tree"
fi

# --- 2. plants ----------------------------------------------------------------
n=0; ok=0; green=0; noapply=0; wrong=0; matchesgreen=0
for f in "${files[@]}"; do
    name="$tier/$(basename "$f" .sh)"
    n=$((n + 1))
    tp=$(stamp)
    pc=$( CHECK=""; source "$f"; printf '%s' "$CHECK" )
    if [ -n "${cache_hit[plant-$(basename "$f" .sh)]:-}" ] && [ -n "${from_cache[$pc]:-}" ]; then
        src=${cache_hit[plant-$(basename "$f" .sh)]%%$'\t'*}
        ok=$((ok + 1))
        printf 'plant-cached\t%s\t0.00\n' "$name" >> "$times"
        record_unit "plant-$(basename "$f" .sh)" plant "$name" ok "$src" ""
        echo "plant $name: red as expected (reused: its key matches ${src:0:12}'s)"
        continue
    fi
    unit _reset
    reset_copy
    unit "plant-$(basename "$f" .sh)" "$name"
    log="$LOGS/$(basename "$f" .sh).log"
    # The EXPECT against the green output, before the plant (rule 17).
    (
        set +e
        CHECK=""; EXPECT=""
        source "$ROOT/scripts/selftest/lib.sh"
        unset -f applied run_check 2>/dev/null
        source "$f"
        g="${green_out[$CHECK]:-}"; from="the baseline"
        if declare -F run_check >/dev/null; then
            run_check > "$log.green" 2>&1
            if [ $? -eq 0 ]; then
                g="$log.green"; from="its unplanted run in its own mode"
            else
                from="the baseline (its mode is red unplanted)"
            fi
        fi
        [ -n "$g" ] || exit 0   # a red baseline is reported above
        if hit=$(grep -m1 -E -- "$EXPECT" "$g"); then
            printf '%s (%s)\n' "$hit" "$from" > "$log.hit"
            exit 13
        fi
        exit 0
    )
    if [ $? -eq 13 ]; then
        matchesgreen=$((matchesgreen + 1))
        printf 'plant\t%s\t%s\n' "$name" "$(lap "$tp")" >> "$times"
        record_unit "plant-$(basename "$f" .sh)" plant "$name" bad "" ""
        echo "plant $name: EXPECT matches the green output -- /$( (EXPECT=""; source "$f"; printf '%s' "$EXPECT") 2>/dev/null)/ matched: $(head -c 200 "$log.hit" | head -1 | sed 's/^[[:space:]]*//')"
        reset_copy
        continue
    fi
    # The reset between the EXPECT check and the plant is no unit's: its
    # `git clean` lists every directory in the copy, and charged to the
    # plant it made every docs file added re-run every plant (T103.11).
    unit _reset
    reset_copy
    unit "plant-$(basename "$f" .sh)"
    (
        set +e
        CHECK=""; EXPECT=""
        # shellcheck source=lib.sh
        source "$ROOT/scripts/selftest/lib.sh"
        unset -f applied run_check 2>/dev/null
        source "$f"
        if ! plant >"$log" 2>&1; then exit 10; fi
        if declare -F applied >/dev/null && ! applied >>"$log" 2>&1; then exit 10; fi
        printf '$ %s\n=== check output ===\n' "$CHECK" >> "$log"
        if declare -F run_check >/dev/null; then
            run_check >>"$log" 2>&1
        else
            bash -c "$CHECK" >>"$log" 2>&1
        fi
        rc=$?
        [ "$rc" -eq 0 ] && exit 11
        # Only the check's own output is searched: the plant's edit log and
        # the command line are above the marker, and a command that names
        # the very thing EXPECT looks for would otherwise match itself.
        # The section is written to a file and read from it, not piped:
        # `grep -m1` exits on its first hit, `sed` still writing then dies
        # of SIGPIPE, and under pipefail a match read as a miss ("red, but
        # not by name") whenever the hit came early in a long log
        # (R-k-close-15, M97/T97.12's churn test lengthened `just gpu`'s).
        sed -n '/^=== check output ===$/,$p' "$log" > "$log.out"
        if hit=$(grep -m1 -E -- "$EXPECT" "$log.out"); then
            printf '%s\n' "$hit" > "$log.hit"
            exit 0
        fi
        printf '%s\n' "$EXPECT" > "$log.hit"
        exit 12
    )
    prc=$?
    printf 'plant\t%s\t%s\n' "$name" "$(lap "$tp")" >> "$times"
    record_unit "plant-$(basename "$f" .sh)" plant "$name" "$([ "$prc" -eq 0 ] && echo ok || echo bad)" "" ""
    case $prc in
        0)  ok=$((ok + 1))
            echo "plant $name: red as expected -- $(head -c 160 "$log.hit" | head -1 | sed 's/^[[:space:]]*//')" ;;
        10) noapply=$((noapply + 1))
            echo "plant $name: edit did not apply"
            tail -3 "$log" | sed 's/^/    | /' ;;
        11) green=$((green + 1))
            echo "plant $name: stayed green -- expected red" ;;
        *)  wrong=$((wrong + 1))
            echo "plant $name: red, but not by name -- expected /$(cat "$log.hit" 2>/dev/null)/ (log $log)"
            tail -3 "$log" | sed 's/^/    | /' ;;
    esac
done
unit _reset
reset_copy

secs=$(( $(date +%s) - t0 ))
echo "selftest $tier: $n plants -- $ok red as expected, $green stayed green, $noapply edit did not apply, $wrong red for another reason, $matchesgreen whose EXPECT matches the green output; baseline $((nb - bad))/$nb green; ${secs} s"
[ "$ok" -eq "$n" ] && [ "$bad" -eq 0 ]
