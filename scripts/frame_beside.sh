#!/usr/bin/env bash
# The frame arm beside a baseline commit, judged by the timing rule --
# M101/T101.12 (docs/results-consumers.md, "The timing rule";
# docs/results-competitive.md §8, "T101.12"). A measurement recipe, not a
# gate: no pre-commit test depends on an idle machine (the owner's rule,
# 2026-11-21), so `just ci` does not run it. A milestone close runs it
# beside `just compare`.
#
#   just frame-beside <base> [head]       head defaults to HEAD
#
# Both builds of the frame arm (benches-competitive/arms/frame), plain and
# `--features observe`, are built at each commit in a detached worktree
# under target/frame-beside/, with a target directory per commit (one
# shared between commits serves one commit's proc-macro to another,
# scripts/size_diff.sh found). A commit is built, never the working tree,
# so the record names what it measured.
#
# **Pinned** (the owner's ruling, 2026-12-14): every run is on one P-core,
# `taskset -c $BESIDE_CPU` (default 2). Unpinned, quiet sessions of the
# same two binaries differed by up to 9 points on one row against 1.2
# pinned, because a hybrid CPU's scheduler may place a run on an E-core.
#
# Interleaved run by run, BESIDE_RUNS a side (default 8), at 100, 1 000
# and 3 000 rows, `<bin> <n> 200` as competitors.sh invokes it. The judge
# (scripts/frame_beside_judge.py) prints every row and fails, by name and
# amount, a judged row over its ceiling.
set -uo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"
export LC_ALL=C

base=${1:?usage: frame_beside.sh <base> [head]}
head=${2:-HEAD}
RUNS=${BESIDE_RUNS:-8}
CPU=${BESIDE_CPU:-2}
ITERS=200

ROOT=$PWD
W=$ROOT/target/frame-beside
mkdir -p "$W"

resolve() { git rev-parse --verify -q "$1^{commit}" || { echo "frame-beside: '$1' is not a commit" >&2; exit 2; }; }
b=$(resolve "$base"); h=$(resolve "$head")
command -v taskset >/dev/null || { echo "frame-beside: no taskset" >&2; exit 2; }
[ "$b" != "$h" ] || echo "frame-beside: base and head are the same commit; every row should hold" >&2

# arm SHA FEATURE -> path of that build of the frame arm at SHA
arm() {
    local sha=$1 feat=$2 wt=$W/wt-$1 out=$W/frame-$2-${1:0:8} log=$W/frame-$2-${1:0:8}.log
    local flags=(); [ "$feat" = observe ] && flags=(--features observe)
    [ -x "$out" ] && { echo "$out"; return 0; }
    if [ ! -d "$wt" ]; then
        git worktree add -q --detach "$wt" "$sha" >/dev/null 2>&1 \
            || { echo "frame-beside: could not add a worktree for $sha" >&2; return 1; }
    fi
    ( cd "$wt/benches-competitive" && CARGO_TARGET_DIR=$W/target-${sha:0:8} \
        cargo build --locked --release -q -p fulgurite-frame "${flags[@]}" ) >"$log" 2>&1 \
        || { tail -12 "$log" >&2; echo "frame-beside: the $feat frame arm does not build at ${sha:0:8} (see $log)" >&2; return 1; }
    # Copied at once: the plain and observe builds share one binary path.
    cp "$W/target-${sha:0:8}/release/fulgurite-frame" "$out" || return 1
    echo "$out"
}

declare -A BIN
for side in base head; do
    sha=$b; [ $side = head ] && sha=$h
    for feat in plain observe; do
        BIN[$side/$feat]=$(arm "$sha" "$feat") || exit 1
    done
done

OUT=$W/${b:0:8}-${h:0:8}-$(date +%s).tsv
echo "frame-beside: ${b:0:8} (base) beside ${h:0:8} (head), $RUNS runs a side, cpu $CPU, load $(cut -d' ' -f1 /proc/loadavg)"
for ((run = 1; run <= RUNS; run++)); do
    for n in 100 1000 3000; do
        for feat in plain observe; do
            for side in base head; do
                taskset -c "$CPU" "${BIN[$side/$feat]}" "$n" "$ITERS" 2>/dev/null | awk -v s="$side" -v a="$feat" -v n="$n" -v r="$run" '
                    { line=$0; sub(/[ \t]*\([0-9]+ rows\)[ \t]*$/, "", line)
                      if (match(line, /^fulgurite\//)) { rest=substr(line, RLENGTH+1)
                        if (match(rest, /[0-9.]+ us$/)) { v=substr(rest, RSTART); sub(/ us$/, "", v)
                          m=substr(rest, 1, RSTART-1); gsub(/[ \t]+$/, "", m)
                          printf "%s\t%s\t%s\t%s\t%s\t%s\n", s, a, n, m, r, v } } }' >> "$OUT"
            done
        done
    done
    echo "frame-beside: run $run of $RUNS, load $(cut -d' ' -f1 /proc/loadavg)"
done
echo "frame-beside: samples in $OUT"
python3 scripts/frame_beside_judge.py "$OUT"
