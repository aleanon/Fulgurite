#!/usr/bin/env bash
# `just consumers`: the desktop rows of docs/results-consumers.md, as the
# builds stand -- M92/T92.5. A record, not a gate: it prints what that
# document states, beside the ceiling the document sets, and fails only
# when a build, a launch or a read fails. T92.100 re-runs it at the close.
#
# `examples/minimal` is the artifact for all three desktop archetypes,
# built ALONE (`-p minimal`, one cargo invocation per feature set, so no
# other package's features are unified into it) and copied out to
# target/consumers/ at once, because every feature set writes the same
# path:
#
#   default   no features: the software canvas on softbuffer;
#   gpu       `--features gpu`: the nearest build to a GPU-only desktop
#             that exists (it ADDS the GPU to the software presenter);
#   agent     `--features fulgurite-winit/agent,fulgurite-widgets/observe`:
#             only so `app.perf` can be asked. A default build has no
#             endpoint, so its input latency is read from this one.
#
# What it prints, per subcommand (no argument: all of them, in order):
#
#   count     crates in the normal dependency graph, K2's method
#             (docs/plan-iced-roadmap.md K2) on the application:
#             `cargo tree -p minimal -e normal --prefix none`, `(*)`
#             stripped, deduplicated; and which display stacks are in it.
#   size      `.text` of the default and gpu builds, Cargo's default
#             release profile (the column docs/results-embedded.md gates).
#   rss       idle `VmRSS` four seconds after start, three launches, the
#             median (docs/results-gpu.md §5's method), for the default
#             build and for the gpu build forced onto the software canvas.
#             The gpu build ON a GPU is measured only when the startup
#             line names an adapter that is not a software rasteriser;
#             llvmpipe or lavapipe is refused, never recorded.
#   latency   click to presented, `app.perf`'s `last.input_latency_ns`,
#             the maximum of five clicks a launch (scripts/ui_check.py's
#             quantity), eight launches.
#   build     wall time of a clean release build of `-p minimal` into an
#             empty target directory, three times.
#
# `rss` and `latency` open windows: they need DISPLAY, and skip with 77
# without one. `latency` and `build` are timings: each prints the load
# average beside its figures, and waits (up to CONSUMERS_QUIET_WAIT
# seconds, default 600) for a one-minute load under CONSUMERS_QUIET_LOAD
# (default 1.0) before it starts.
set -uo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"
export LC_ALL=C

OUT=target/consumers
mkdir -p "$OUT"
LAUNCH="python3 scripts/live/launch.py --script consumers"
QUIET_LOAD=${CONSUMERS_QUIET_LOAD:-1.0}
QUIET_WAIT=${CONSUMERS_QUIET_WAIT:-600}

text() { size -A "$1" | awk '$1 == ".text" {print $2}'; }
load1() { cut -d' ' -f1 /proc/loadavg; }

wait_quiet() {
    local waited=0
    while awk -v l="$(load1)" -v b="$QUIET_LOAD" 'BEGIN { exit !(l >= b) }'; do
        if [ "$waited" -ge "$QUIET_WAIT" ]; then
            echo "consumers: load $(load1) still at or over $QUIET_LOAD after ${QUIET_WAIT}s; measuring LOADED"
            return 0
        fi
        sleep 10; waited=$((waited + 10))
    done
    echo "consumers: load $(load1) (bound < $QUIET_LOAD), waited ${waited}s"
}

# build NAME [cargo args] -> target/consumers/minimal-NAME
build() {
    local name=$1; shift
    cargo build --release -q -p minimal "$@" || { echo "consumers: build '$name' failed" >&2; return 1; }
    cp target/release/minimal "$OUT/minimal-$name"
}

crates() { cargo tree -p minimal -e normal --prefix none "$@" | sed 's/ (\*)$//' | sort -u; }

cmd_count() {
    local d g
    d=$(crates) || return 1
    g=$(crates --features gpu) || return 1
    echo "consumers: crates: default $(wc -l <<<"$d"), gpu $(wc -l <<<"$g") (cargo tree -p minimal -e normal, deduplicated)"
    echo "consumers: in the default graph: wayland/sctk $(grep -cE '^(wayland|smithay|sctk|calloop-wayland)' <<<"$d"), x11 $(grep -cE '^(x11|xkbcommon-dl|xcursor)' <<<"$d"), drm $(grep -cE '^drm' <<<"$d"), tiny-skia $(grep -cE '^tiny-skia' <<<"$d"), softbuffer $(grep -cE '^softbuffer' <<<"$d")"
    echo "consumers: in the gpu graph: softbuffer $(grep -cE '^softbuffer' <<<"$g"), fontdue $(grep -cE '^fontdue' <<<"$g"), wgpu crates $(grep -cE '^wgpu' <<<"$g")"
}

cmd_size() {
    build default || return 1
    build gpu --features gpu || return 1
    echo "consumers: .text: default $(text "$OUT/minimal-default") B, gpu $(text "$OUT/minimal-gpu") B (release profile, built alone)"
}

need_display() {
    $LAUNCH --display-only || exit $?
}

# rss_leg LEG EXE WANT-BACKEND-REGEX [K=V] -> prints `rss: LEG <kB>` x3
rss_leg() {
    local leg=$1 exe=$2 want=$3 env=${4:-} run line kb vals=()
    for run in 1 2 3; do
        # shellcheck disable=SC2086
        kb=$($LAUNCH --leg "rss-$leg-$run" --exe "$exe" ${env:+--env "$env"} --no-agent --settle 4 \
            -- sh -c 'awk "/^VmRSS/ {print \$2}" /proc/$1/status' _ '{pid}' | grep -E '^[0-9]+$') \
            || { echo "consumers: rss $leg launch $run failed" >&2; return 1; }
        line=$(grep -m1 -E '^fulgurite: (gpu \(|software)' "target/live/consumers-rss-$leg-$run.log" || true)
        if ! grep -qE "$want" <<<"$line"; then
            echo "consumers: rss $leg: NOT MEASURED -- the launch started on '$line' (want /$want/)"
            return 0
        fi
        vals+=("$kb")
    done
    printf '%s\n' "${vals[@]}" | sort -n | awk -v leg="$leg" -v all="${vals[*]}" -v line="$line" \
        'NR == 2 { printf "consumers: rss %s: median %d kB (%.1f MB) of [%s], backend line \"%s\"\n", leg, $1, $1 / 1024, all, line }'
}

cmd_rss() {
    need_display
    [ -x "$OUT/minimal-default" ] && [ -x "$OUT/minimal-gpu" ] || cmd_size || return 1
    rss_leg default "$OUT/minimal-default" '^fulgurite: software' || return 1
    rss_leg gpu-forced-software "$OUT/minimal-gpu" '^fulgurite: software' FULGURITE_BACKEND=software || return 1
    # The reference GPU or nothing: a software rasteriser's timing or
    # footprint is not the GPU's.
    if ! nvidia-smi >/dev/null 2>&1; then
        echo "consumers: rss gpu: NOT MEASURED -- nvidia-smi fails, so the reference GPU's driver is not loaded; a software Vulkan adapter is not recorded in its place"
    else
        rss_leg gpu "$OUT/minimal-gpu" '^fulgurite: gpu \(' FULGURITE_BACKEND=gpu || return 1
        if grep -qiE 'llvmpipe|lavapipe|swiftshader' target/live/consumers-rss-gpu-1.log; then
            echo "consumers: rss gpu: NOT MEASURED -- the adapter above is a software rasteriser; discard that line"
        fi
    fi
}

cmd_latency() {
    need_display
    build agent --features fulgurite-winit/agent,fulgurite-widgets/observe || return 1
    wait_quiet
    local run out vals=()
    for run in 1 2 3 4 5 6 7 8; do
        out=$($LAUNCH --leg "latency-$run" --exe "$OUT/minimal-agent" --expect-strategy Boundaries \
            -- python3 scripts/consumer_latency.py) || { echo "$out"; echo "consumers: latency launch $run failed" >&2; return 1; }
        grep -E '^latency: ' <<<"$out"
        vals+=("$(awk '/^latency: / {print $3}' <<<"$out")")
    done
    printf '%s\n' "${vals[@]}" | sort -n | awk -v load="$(load1)" \
        '{ v[NR] = $1 } END { printf "consumers: latency: click to presented, max of 5 clicks a launch, 8 launches: min %.3f ms, median %.3f ms, max %.3f ms (load %s after)\n", v[1], (v[4] + v[5]) / 2, v[NR], load }'
}

cmd_build() {
    local run t0 t1 dir vals=()
    for run in 1 2 3; do
        wait_quiet
        dir=$(mktemp -d "${TMPDIR:-/tmp}/consumers-build.XXXXXX")
        t0=$(date +%s.%N)
        CARGO_TARGET_DIR=$dir cargo build --release -q -p minimal || { rm -rf "$dir"; return 1; }
        t1=$(date +%s.%N)
        rm -rf "$dir"
        vals+=("$(awk -v a="$t0" -v b="$t1" 'BEGIN { printf "%.1f", b - a }')")
        echo "consumers: clean build $run: ${vals[-1]} s (load $(load1) after)"
    done
    printf '%s\n' "${vals[@]}" | sort -n | awk -v n="$(nproc)" \
        '{ v[NR] = $1 } END { printf "consumers: clean build: release, -p minimal, empty target dir, %d jobs: min %.1f s, median %.1f s, max %.1f s\n", n, v[1], v[2], v[NR] }'
}

rc=0
for c in ${*:-count size rss latency build}; do
    case $c in
        count|size|rss|latency|build) "cmd_$c" || rc=1 ;;
        *) echo "consumers: unknown subcommand '$c' (count size rss latency build)" >&2; exit 2 ;;
    esac
done
exit "$rc"
