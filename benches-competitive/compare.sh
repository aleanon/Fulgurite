#!/usr/bin/env bash
# `just compare`: the comparison in docs/results-competitive.md, measured
# at the commit that is checked out, and written into that document with
# the SHA and the date -- M92/T92.1 (R-g-critic-1).
#
# The review's finding was that the table described a build hundreds of
# commits old, taken on a loop no application runs, and could not be
# re-run without another project on disk. So this is one command that
# builds every arm from this repository (`competitors.sh build`; the
# Lumen arms alone need a Lumen checkout, and skip by name without one),
# measures them, and rewrites the dated section of the document. T92.100
# runs it again at M92's close.
#
#   ./compare.sh                 build, measure, write the document
#   ./compare.sh measure         build and measure into build/compare/ only
#   ./compare.sh write [TSV]     re-render the document from a measurement
#   ./compare.sh rss ARM...      only those arms' idle RSS rows, on stdout
#                                (no quiet wait, no document)
#
# WHAT IS MEASURED
#
#   frame   every frame arm at each N of $NS (100 1000 3000), both
#           workloads where the arm has them. Each run is one invocation
#           of `competitors.sh run`, which is itself a minimum of 200
#           iterations (the C, fulgurite, Slint and GPUI arms) or criterion's median
#           of 20 samples (iced, masonry, egui, Lumen).
#           fulgurite's two arms: $RUNS runs (8), interleaved.
#           Every other arm: $RUNS_FOREIGN runs (default: the same 8).
#   vello   `vello-cpu-arm --features simd,threads`, 16 vello threads,
#           $RUNS runs: our software canvas against vello_cpu, both
#           rasterising the same scene (`just vello`).
#   size    `foreign/measure.sh size` for every app arm.
#   rss     `foreign/measure.sh rss` (median of 3 launches, 4 s) for the
#           arms that draw on the CPU and load no GL: fulgurite's. GTK,
#           iced, Xilem, Slint, GPUI and Lumen render through GL or wgpu, and Qt
#           loads Mesa's GL integration at start on a nested X server (its
#           app idled at 96.8 MB there on 2026-11-18; on the desktop's
#           NVIDIA X server it maps no GL driver and draws its widgets on
#           the CPU), so their resident size is the display's and the
#           driver's as much as theirs. They are measured only when
#           `nvidia-smi` succeeds (the reference GPU's driver is loaded),
#           and print NOT MEASURED with that reason otherwise. A software
#           GL or Vulkan adapter is never recorded in the GPU's place:
#           the figure is the GPU's only when every launch's pid is in
#           the driver's process list (R-g-close-81; `measure.sh`'s
#           MEASURE_ON_CARD), and is kept as `rss_offcard`, rendered as
#           not on the card, otherwise. A nested X server (Xephyr) gives
#           Qt, GTK and Slint Mesa's GL whatever the card.

#
# Every row is kept, run by run, in build/compare/<sha>.tsv:
#
#   kind  arm  workload  n  metric  run  value  unit
#
# QUIET. A comparison taken beside a compile is evidence about the
# compile. The measurement waits for a one-minute load under
# $COMPARE_QUIET_LOAD (1.0) for up to $COMPARE_QUIET_WAIT seconds (900),
# prints the load at the start and the end, and writes both into the
# document. Run it through `just compare`, which holds the bench lock.
#
# It needs DISPLAY (GTK realizes a window; the app arms open one) and
# refuses to start without it. It never opens anything on a display it
# was not given.
set -uo pipefail
export LC_ALL=C

HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
REPO=$(cd "$HERE/.." && pwd)
C=$HERE/competitors.sh
OUT=$HERE/build/compare
DOC=$REPO/docs/results-competitive.md

NS=${NS:-100 1000 3000}
RUNS=${RUNS:-8}
RUNS_FOREIGN=${RUNS_FOREIGN:-$RUNS}
QUIET_LOAD=${COMPARE_QUIET_LOAD:-1.0}
QUIET_WAIT=${COMPARE_QUIET_WAIT:-900}

FULGURITE_ARMS="fulgurite fulgurite-observe"
FOREIGN_FRAME_ARMS="gtk qt gtk-bench5 qt-bench5 slint gpui iced masonry egui lumen lumen-memoized lumen-semantics"
APP_ARMS="fulgurite-app fulgurite-lean qt-app gtk-app slint-app iced-app xilem-app gpui-app lumen-app"
# The app arms that draw on the CPU and load no GL, so whose idle RSS does
# not depend on which GPU driver is loaded.
CPU_APP_ARMS="fulgurite-app fulgurite-lean"

die() { echo "compare: $*" >&2; exit 2; }
load1() { cut -d' ' -f1 /proc/loadavg; }

wait_quiet() {
  local waited=0
  while awk -v l="$(load1)" -v b="$QUIET_LOAD" 'BEGIN { exit !(l >= b) }'; do
    if [ "$waited" -ge "$QUIET_WAIT" ]; then
      echo "compare: load $(load1) still at or over $QUIET_LOAD after ${QUIET_WAIT}s; measuring LOADED"
      return 0
    fi
    sleep 10; waited=$((waited + 10))
  done
  echo "compare: load $(load1) (bound < $QUIET_LOAD), waited ${waited}s"
}

sha() {
  local s; s=$(git -C "$REPO" rev-parse --short=8 HEAD) || die "not a git checkout"
  # The measured tree, said honestly: a dirty tree is not the commit.
  if [ -n "$(git -C "$REPO" status --porcelain --untracked-files=no -- crates benches-competitive Cargo.toml Cargo.lock)" ]; then
    s="$s+dirty"
  fi
  echo "$s"
}

# rows KIND RUN < competitors.sh rows  -> TSV rows with kind and run added
rows() { awk -F'\t' -v k="$1" -v r="$2" 'NF >= 5 { printf "%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n", k, $1, $2, $3, $4, r, $5, $6 }'; }

# one ARM N WORKLOAD RUN: one run of one arm, appended to $TSV. A Lumen
# arm with no checkout is recorded as a skip, once; any other failure is
# a failed comparison.
one() {
  local arm=$1 n=$2 wl=$3 run=$4 out rc
  out=$("$C" run "$arm" "$n" "$wl" 2>"$OUT/err.log"); rc=$?
  if [ "$rc" -eq 77 ]; then
    grep -q "^skip	$arm	" "$TSV" || printf 'skip\t%s\t-\t-\t%s\t-\t-\t-\n' "$arm" "$(head -n1 "$OUT/err.log")" >> "$TSV"
    return 77
  fi
  [ "$rc" -eq 0 ] || { cat "$OUT/err.log" >&2; die "$arm $n $wl failed (exit $rc)"; }
  [ -n "$out" ] || die "$arm $n $wl printed no rows"
  rows frame "$run" <<<"$out" >> "$TSV"
}

workloads_of() { bash -c 'source "$1"; echo "${WORKLOADS[$2]}"' _ "$C" "$1"; }

cmd_measure() {
  [ -n "${DISPLAY:-}" ] || die "no DISPLAY: GTK realizes a window and the app arms open one. Give it a display; it will not pick one."
  mkdir -p "$OUT"
  local s; s=$(sha)
  TSV=$OUT/$s.tsv
  echo "compare: building every arm (competitors.sh build)"
  "$C" build > "$OUT/build.log" 2>&1 || { grep -E 'FAILED|SKIP' "$OUT/build.log" "$HERE/build/status.tsv" >&2; die "an arm failed to build; see $OUT/build.log"; }
  if grep -q FAILED "$HERE/build/status.tsv"; then grep FAILED "$HERE/build/status.tsv" >&2; die "an arm failed to build"; fi
  ( cd "$HERE" && cargo build --locked --release -q -p vello-cpu-arm --features simd,threads ) || die "the vello arm failed to build"

  : > "$TSV"
  {
    printf 'meta\tsha\t-\t-\t%s\t-\t-\t-\n' "$s"
    printf 'meta\tdate\t-\t-\t%s\t-\t-\t-\n' "$(date +%F)"
    printf 'meta\tdisplay\t-\t-\t%s\t-\t-\t-\n' "$DISPLAY"
    printf 'meta\tcpu\t-\t-\t%s\t-\t-\t-\n' "$(awk -F': ' '/model name/ {print $2; exit}' /proc/cpuinfo)"
    printf 'meta\tgovernor\t-\t-\t%s\t-\t-\t-\n' "$(cat /sys/devices/system/cpu/cpu0/cpufreq/scaling_governor 2>/dev/null || echo unknown)"
    printf 'meta\truns\t-\t-\t%s\t-\t-\t-\n' "$RUNS"
    printf 'meta\truns_foreign\t-\t-\t%s\t-\t-\t-\n' "$RUNS_FOREIGN"
    printf 'meta\tgtk4\t-\t-\t%s\t-\t-\t-\n' "$(pkg-config --modversion gtk4 2>/dev/null || echo absent)"
    printf 'meta\tqt6\t-\t-\t%s\t-\t-\t-\n' "$(pkg-config --modversion Qt6Widgets 2>/dev/null || echo absent)"
  } >> "$TSV"

  wait_quiet
  printf 'meta\tload_start\t-\t-\t%s\t-\t-\t-\n' "$(load1)" >> "$TSV"
  echo "compare: start: $(uptime)"

  # fulgurite, interleaved: run r of each arm at each N before run r+1.
  local run arm n wl
  for run in $(seq "$RUNS"); do
    for n in $NS; do
      for arm in $FULGURITE_ARMS; do
        for wl in point churn; do one "$arm" "$n" "$wl" "$run"; done
      done
    done
    echo "compare: fulgurite run $run of $RUNS (load $(load1))"
  done
  printf 'meta\tload_after_fulgurite\t-\t-\t%s\t-\t-\t-\n' "$(load1)" >> "$TSV"

  # The rasteriser arm.
  for run in $(seq "$RUNS"); do
    ( cd "$HERE" && VELLO_THREADS=16 ./target/release/vello-cpu-arm ) \
      | awk -v r="$run" '
          /^(tally window|720p|1080p|1440p|4K)/ {
            label = $1; if ($1 == "tally") { label = "tally window"; off = 1 } else off = 0
            printf "vello\tfulgurite\traster\t%s\t%s\t%s\t%s\tms\n", $(2 + off), label, r, $(3 + off)
            printf "vello\tvello_cpu\traster\t%s\t%s\t%s\t%s\tms\n", $(2 + off), label, r, $(4 + off)
          }' >> "$TSV" || die "the vello arm failed"
  done
  grep -q '^vello	' "$TSV" || die "the vello arm printed no rows"
  echo "compare: vello done (load $(load1))"

  # The foreign frame arms.
  for arm in $FOREIGN_FRAME_ARMS; do
    local skipped=0
    for wl in $(workloads_of "$arm"); do
      for n in $NS; do
        for run in $(seq "$RUNS_FOREIGN"); do
          one "$arm" "$n" "$wl" "$run"; [ $? -eq 77 ] && { skipped=1; break 3; }
        done
      done
    done
    if [ "$skipped" -eq 1 ]; then echo "compare: $arm SKIPPED: $(head -n1 "$OUT/err.log")"
    else echo "compare: $arm done (load $(load1))"; fi
  done
  printf 'meta\tload_end\t-\t-\t%s\t-\t-\t-\n' "$(load1)" >> "$TSV"
  echo "compare: end:   $(uptime)"

  # Size, and idle RSS where it is this machine's to give.
  local gpu=0 v rc
  nvidia-smi >/dev/null 2>&1 && gpu=1
  printf 'meta\treference_gpu\t-\t-\t%s\t-\t-\t-\n' "$([ $gpu -eq 1 ] && echo loaded || echo 'not loaded (nvidia-smi fails)')" >> "$TSV"
  for arm in $APP_ARMS; do
    v=$("$C" size "$arm" 2>"$OUT/err.log"); rc=$?
    if [ "$rc" -eq 77 ]; then
      grep -q "^skip	$arm	" "$TSV" || printf 'skip\t%s\t-\t-\t%s\t-\t-\t-\n' "$arm" "$(head -n1 "$OUT/err.log")" >> "$TSV"
      continue
    fi
    [ "$rc" -eq 0 ] || die "size $arm failed"
    printf 'size\t%s\t-\t-\tsize\t1\t%s\t-\n' "$arm" "$(cut -f3 <<<"$v")" >> "$TSV"
    rss_row "$arm" "$gpu" >> "$TSV" || die "rss $arm failed"
    echo "compare: $arm sized"
  done
  echo "compare: wrote $TSV"
}

# One app arm's `rss` row (and, for a GPU arm off the card, its
# `rss_offcard` row) on stdout. $2 is whether the reference GPU's driver
# answers at all.
rss_row() {
  local arm=$1 gpu=$2 v
  case " $CPU_APP_ARMS " in
    *" $arm "*) cpu=1 ;;
    *) cpu=0 ;;
  esac
  if [ "$cpu" -eq 1 ]; then
    v=$("$C" rss "$arm") || return 1
    printf 'rss\t%s\t-\t-\trss\t1\t%s\t-\n' "$arm" "$(cut -f3 <<<"$v")"
  elif [ "$gpu" -eq 1 ]; then
    # The driver answering says nothing about where this arm drew: on a
    # nested X server Qt, GTK and Slint get Mesa's software GL whatever
    # the card (R-g-close-81). So the figure is the GPU's only when all
    # three launches were in the driver's process list.
    v=$(MEASURE_ON_CARD=1 "$C" rss "$arm") || return 1
    local mb on
    mb=$(cut -f3 <<<"$v"); on=$(cut -f4 <<<"$v")
    if [ "$on" = "on-card 3/3" ]; then
      printf 'rss\t%s\t-\t-\trss\t1\t%s\t-\n' "$arm" "$mb"
    else
      printf 'rss\t%s\t-\t-\trss\t1\t%s\t-\n' "$arm" "NOT ON THE CARD"
      printf 'rss\t%s\t-\t-\trss_offcard\t1\t%s\t%s\n' "$arm" "$mb" "${on:-on-card ?/3}"
    fi
  else
    printf 'rss\t%s\t-\t-\trss\t1\t%s\t-\n' "$arm" "NOT MEASURED"
  fi
}

cmd_write() {
  local tsv=${1:-}
  [ -n "$tsv" ] || tsv=$OUT/$(sha).tsv
  [ -s "$tsv" ] || die "no measurement at $tsv (run: compare.sh measure)"
  python3 -I "$HERE/compare_render.py" "$tsv" "$DOC" || die "could not write $DOC"
}

case ${1:-all} in
  all)     cmd_measure && cmd_write "$TSV" ;;
  measure) cmd_measure ;;
  write)   shift; cmd_write "${1:-}" ;;
  rss)     shift; g=0; nvidia-smi >/dev/null 2>&1 && g=1
           for a in "$@"; do rss_row "$a" "$g" || die "rss $a failed"; done ;;
  *) die "unknown command: $1 (measure, write, or none for both)" ;;
esac
