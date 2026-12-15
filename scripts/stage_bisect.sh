#!/usr/bin/env bash
# Which commit moved a stage row of the frame arm -- M101/T101.6
# (docs/plan-measured-regressions.md). A measurement recipe, not a gate
# (the owner's rule, 2026-11-21: no pre-commit test depends on an idle
# machine).
#
#   just stage-bisect <good> <bad> "<row>" [rows]
#
#   row   a row the arm prints, e.g. "+paint", "+render (damage)",
#         "+paint +observe", "pump (Host)"
#   rows  the arm's row count (default 3000)
#
# The frame arm (benches-competitive/arms/frame) is built with `observe`
# at each commit, in a detached worktree under target/m101/ with a target
# directory of its own (one shared between commits serves one commit's
# proc-macro to another; scripts/size_diff.sh found that). It is run
# pinned to one P-core (`taskset -c $STAGE_CPU`, default 2: this machine is
# a hybrid CPU, and an E-core runs the same code about 30% slower).
#
# **What judges a step.** The arm's rows run one after another in one
# process, with no switch to start and stop a counter, so `perf stat`
# cannot count one row; and an old commit cannot be given one, since the
# arm's API calls changed at M62 and M99. So a step is judged by the row's
# own figure -- the minimum over the arm's frames -- with the two commits
# interleaved run by run, STAGE_RUNS a side (default 8), medians compared.
# Beside it the recipe prints each commit's **instructions per frame of the
# whole arm** (`perf stat -e cpu_core/instructions/u` at two frame counts,
# differenced so start-up cancels), which no load can move: a step the
# timing blames and the count does not see is printed as such.
#
# The bisect:
#   1. good and bad are measured beside each other. Their row difference
#      is the step; under STAGE_MIN_STEP percent (default 4) of good it
#      refuses ("no step to bisect").
#   2. Each midpoint on the ancestry path is measured beside good, and
#      blamed when its median is at least half the step over good's.
#   3. The result is the first commit blamed, with every reading printed.
# A commit whose arm does not build is reported and the bisect stops
# there, naming the range left; it is never skipped (a skip hides a range).
set -uo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"
export LC_ALL=C

good=${1:?usage: stage_bisect.sh <good> <bad> "<row>" [rows]}
bad=${2:?usage: stage_bisect.sh <good> <bad> "<row>" [rows]}
row=${3:?usage: stage_bisect.sh <good> <bad> "<row>" [rows]}
n=${4:-3000}
RUNS=${STAGE_RUNS:-8}
CPU=${STAGE_CPU:-2}
MIN_STEP=${STAGE_MIN_STEP:-4}
ITERS=200

ROOT=$PWD
W=$ROOT/target/m101
mkdir -p "$W"
LOG=$W/stage-bisect-$(date +%s).log

resolve() { git rev-parse --verify -q "$1^{commit}" || { echo "stage-bisect: '$1' is not a commit" >&2; exit 2; }; }
g=$(resolve "$good"); b=$(resolve "$bad")
git merge-base --is-ancestor "$g" "$b" || { echo "stage-bisect: $good is not an ancestor of $bad" >&2; exit 2; }
command -v taskset >/dev/null || { echo "stage-bisect: no taskset" >&2; exit 2; }
taskset -c "$CPU" perf stat -e cpu_core/instructions/u -x, true >/dev/null 2>&1 \
    || echo "stage-bisect: perf cannot count cpu_core instructions here (perf_event_paranoid $(cat /proc/sys/kernel/perf_event_paranoid)); timings only" >&2

say() { echo "$*" | tee -a "$LOG"; }

# arm SHA -> path of the observe build of the frame arm at SHA
arm() {
    local sha=$1 wt=$W/wt-$1 out=$W/frame-observe-${1:0:8} log=$W/frame-observe-${1:0:8}.log
    [ -x "$out" ] && { echo "$out"; return 0; }
    if [ ! -d "$wt" ]; then
        git worktree add -q --detach "$wt" "$sha" >/dev/null 2>&1 \
            || { echo "stage-bisect: could not add a worktree for $sha" >&2; return 1; }
    fi
    # **The arm's name at that commit** (M102/T102.1): the project was
    # `lumen-static` until 2026-10-12, so before the rename the arm is
    # `lumen-static-frame`, and a recipe that named `fulgurite-frame`
    # could not build any commit before it.
    local pkg
    pkg=$(awk -F'"' '/^name *=/ { print $2; exit }' "$wt/benches-competitive/arms/frame/Cargo.toml" 2>/dev/null)
    [ -n "$pkg" ] || { echo "stage-bisect: no frame arm manifest at ${sha:0:8}" >&2; return 1; }
    ( cd "$wt/benches-competitive" && CARGO_TARGET_DIR=$W/stage-target-${sha:0:8} \
        cargo build --locked --release -q -p "$pkg" --features observe ) >"$log" 2>&1 \
        || { tail -12 "$log" >&2; echo "stage-bisect: the frame arm ($pkg) does not build at ${sha:0:8} (see $log)" >&2; return 1; }
    cp "$W/stage-target-${sha:0:8}/release/$pkg" "$out" || return 1
    echo "$out"
}

# value BIN -> the row's figure from one run
value() {
    taskset -c "$CPU" "$1" "$n" "$ITERS" 2>/dev/null | awk -v r="$row" '
        { line=$0; sub(/^(fulgurite|lumen-static)\//, "", line); sub(/[ \t]*\([0-9]+ rows\)[ \t]*$/, "", line)
          if (match(line, /[0-9.]+ us$/)) { v=substr(line, RSTART); sub(/ us$/, "", v)
            m=substr(line, 1, RSTART-1); gsub(/[ \t]+$/, "", m); if (m == r) { print v; found=1 } } }
        END { if (!found) exit 1 }'
}

# ipf BIN -> instructions per frame of the whole arm, or "n/a"
ipf() {
    local a c
    a=$(taskset -c "$CPU" perf stat -x, -e cpu_core/instructions/u "$1" "$n" 100 2>&1 >/dev/null | awk -F, '/instructions/ {print $1}')
    c=$(taskset -c "$CPU" perf stat -x, -e cpu_core/instructions/u "$1" "$n" 200 2>&1 >/dev/null | awk -F, '/instructions/ {print $1}')
    if [[ $a =~ ^[0-9]+$ && $c =~ ^[0-9]+$ ]]; then echo $(( (c - a) / 100 )); else echo n/a; fi
}

median() { sort -g | awk '{ v[NR] = $1 } END { if (NR % 2) print v[(NR + 1) / 2]; else print (v[NR / 2] + v[NR / 2 + 1]) / 2 }'; }

# beside BIN_A BIN_B -> "median_a median_b", interleaved run by run
beside() {
    local i va vb as=() bs=()
    for ((i = 0; i < RUNS; i++)); do
        va=$(value "$1") || { echo "stage-bisect: row '$row' not printed by $1" >&2; return 1; }
        vb=$(value "$2") || { echo "stage-bisect: row '$row' not printed by $2" >&2; return 1; }
        as+=("$va"); bs+=("$vb")
    done
    echo "$(printf '%s\n' "${as[@]}" | median) $(printf '%s\n' "${bs[@]}" | median)"
}

say "stage-bisect: row '$row' at $n rows, ${g:0:8} (good) .. ${b:0:8} (bad), $RUNS runs a side, cpu $CPU, load $(cut -d' ' -f1 /proc/loadavg)"
G=$(arm "$g") || exit 1
B=$(arm "$b") || exit 1
read -r mg mb < <(beside "$G" "$B") || exit 1
step=$(awk -v a="$mg" -v c="$mb" 'BEGIN { printf "%.2f", c - a }')
pct=$(awk -v a="$mg" -v c="$mb" 'BEGIN { printf "%.1f", 100 * (c - a) / a }')
say "  good ${g:0:8}: $mg us, $(ipf "$G") instr/frame"
say "  bad  ${b:0:8}: $mb us, $(ipf "$B") instr/frame  (step $step us, $pct%)"
if awk -v p="$pct" -v m="$MIN_STEP" 'BEGIN { exit !(p < m) }'; then
    say "stage-bisect: no step to bisect: $pct% is under STAGE_MIN_STEP $MIN_STEP%"
    exit 1
fi
half=$(awk -v s="$step" 'BEGIN { printf "%.2f", s / 2 }')

mapfile -t path < <(git rev-list --reverse --ancestry-path "$g..$b")
lo=0 hi=$((${#path[@]} - 1))   # path[hi] is bad; the culprit is in path[lo..hi]
while [ "$lo" -lt "$hi" ]; do
    mid=$(((lo + hi) / 2)); m=${path[$mid]}
    M=$(arm "$m") || { say "stage-bisect: stopped: the arm does not build at ${m:0:8}; the culprit is in ${path[$lo]:0:8}..${path[$hi]:0:8} (${#path[@]} commits in all)"; exit 1; }
    read -r a c < <(beside "$G" "$M") || exit 1
    d=$(awk -v a="$a" -v c="$c" 'BEGIN { printf "%.2f", c - a }')
    if awk -v d="$d" -v h="$half" 'BEGIN { exit !(d >= h) }'; then verdict=bad; hi=$mid; else verdict=good; lo=$((mid + 1)); fi
    say "  ${m:0:8}: $c us beside good's $a (+$d, half-step $half) -> $verdict; $(ipf "$M") instr/frame; $(git log -1 --format=%s "$m" | cut -c1-90)"
done
c=${path[$lo]}
say "stage-bisect: first commit blamed for '$row': ${c:0:8} $(git log -1 --format=%s "$c")"
say "stage-bisect: log $LOG"
