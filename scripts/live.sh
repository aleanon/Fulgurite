#!/usr/bin/env bash
# `just live`: every live gate, aggregated (M43/T43.13,
# docs/plan-gate-hygiene.md §2.2). R17-F8: each of these used to exit 0
# on an empty display, so "green" and "never opened a window" looked the
# same, and `check` ran only one of them -- and only when DISPLAY or
# WAYLAND_DISPLAY happened to be set.
#
#   scripts/live.sh              all of them
#   scripts/live.sh NAME...      the named ones (as listed below)
#
# Each script exits 77 when a capability it needs is absent -- a display
# (scripts/live/launch.py, M42/T42.2), `xwd` or an adapter (gpu_parity.sh).
# This prints one line per script:
#
#   <name>: pass | FAIL (exit N) | skip(77) -- <reason>
#
# and a total. It FAILS on any FAIL. It also fails on any skip -- **a skip
# is not a pass** -- unless FULGURITE_ALLOW_SKIP=1, in which case
# scripts/requirement.sh records the skip for `just ci` and it exits 0
# (M94/T94.14). With no FAIL and a refused skip it
# exits 77, so an aggregate above this one (`just ci`) can tell "did not
# run" from "ran and failed".
#
# Ports: the launcher picks free ones from FULGURITE_LIVE_PORT_RANGE when set.
# Logs: target/live/aggregate/<name>.log, one per script, overwritten.
set -uo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"

# name -> command. The order is cheapest first; the list is the one place
# `just live` names its scripts, and `check_live_list` below holds it to
# every live script that exists.
ALL=(
    "live-gate|./scripts/live_gate.sh"
    # M92/T92.20: the tally built for ONE display server and run on it.
    # The Wayland leg starts and stops a headless weston of its own.
    "live-gate-x11|./scripts/live_gate.sh --windowing x11"
    "live-gate-wayland|./scripts/live_gate.sh --windowing wayland"
    # M92/T92.46: a window drawn by a program's own renderer.
    "renderer-seam|./scripts/renderer_seam.sh"
    "wake-gate|./scripts/wake_gate.sh"
    "tasks-drive|./scripts/tasks_drive.sh"
    "panic-drive|./scripts/panic_drive.sh"
    "windows-drive|./scripts/windows_drive.sh"
    "motion-present|./scripts/motion_present.sh"
    # M91/T91.41: a tick-driven animation presents about once a display
    # interval on the software backend.
    "present-rate|./scripts/present_rate.sh"
    # M95/T95.23, T95.24: X roundtrips per frame and presents per resize,
    # counted by a pass-through X proxy; and the panic screen after a resize.
    "resize-cost|./scripts/resize_cost.sh"
    "agent-drive|./scripts/agent_drive.sh"
    "widget-drive|./scripts/widget_drive.sh"
    "hot-window-drive|./scripts/hot_window_drive.sh"
    "gpu-parity|./scripts/gpu_parity.sh"
    "resume-drive|./scripts/resume_drive.sh"
    "device-lost|./scripts/device_lost.sh"
    "windows-rss|./scripts/windows_rss.sh"
    "shader-drive|./scripts/shader_drive.sh"
    # 15 s windows, not the 60 s `just idle-count` measures the Idle
    # figures with: K89d still fires on a stray 5 s wake (docs/results-ci-time.md).
    "idle-count|./scripts/idle_count.sh 15"
    "a11y-drive|./scripts/a11y_drive.sh"
    # M92/T92.5: the idle-memory rows only. The timings (`latency`,
    # `build`) wait for a quiet machine and belong to `just consumers`.
    "consumers-rss|./scripts/consumer_builds.sh rss"
    # On its own bus with the stand-in watcher, so `just ci` never puts an
    # item in the user's panel; the desktop's watcher is `just tray-drive`.
    "tray-drive|./scripts/tray_drive.sh --private-bus"
    # M92/T92.50: the window on an Android emulator it boots headless and
    # stops; 77 without the SDK, the image or /dev/kvm. Last: about a minute.
    "mobile-drive|./scripts/mobile_drive.sh"
)

# Every script that goes through the live launcher is a live gate and must
# be listed above, or a new one would be written, pass alone and never be
# aggregated -- which is R17-F8's shape again.
check_live_list() {
    local f base missing=0
    # Scripts that *run* the launcher, not ones whose comments name it
    # (scripts/drive_window.sh, sourced by them, describes it).
    for f in $(grep -lE 'python3 +scripts/live/launch\.py' scripts/*.sh); do
        base=$(basename "$f")
        [ "$base" = live.sh ] && continue
        if ! printf '%s\n' "${ALL[@]}" | grep -qE "\\|\\./scripts/$base( |\$)"; then
            echo "live: $f uses the live launcher but is not in scripts/live.sh's list" >&2
            missing=1
        fi
    done
    return $missing
}
check_live_list || exit 1

want=("$@")
LOGS=target/live/aggregate
mkdir -p "$LOGS"
n=0; pass=0; fail=0; skip=0
skipped=()
for entry in "${ALL[@]}"; do
    name=${entry%%|*}; cmd=${entry#*|}
    if [ "${#want[@]}" -gt 0 ] && ! printf '%s\n' "${want[@]}" | grep -qx "$name"; then
        continue
    fi
    n=$((n + 1))
    log="$LOGS/$name.log"
    t0=$(date +%s)
    $cmd >"$log" 2>&1 </dev/null
    rc=$?
    secs=$(( $(date +%s) - t0 ))
    last=$(grep -v '^[[:space:]]*$' "$log" | tail -1 | cut -c1-160)
    case $rc in
        0)  pass=$((pass + 1)); echo "$name: pass (${secs} s)" ;;
        77) skip=$((skip + 1)); skipped+=("$name|${last:-no reason printed}")
            echo "$name: skip(77) -- ${last:-no reason printed}" ;;
        *)  fail=$((fail + 1)); echo "$name: FAIL (exit $rc, ${secs} s) -- ${last:-no output} (log $log)" ;;
    esac
done
[ "$n" -gt 0 ] || { echo "live: no such script: ${want[*]}" >&2; exit 2; }

echo "live: $n scripts -- $pass passed, $fail failed, $skip skipped"
[ "$fail" -eq 0 ] || exit 1
if [ "$skip" -gt 0 ]; then
    # M94/T94.14: accepted only through requirement.sh, which records it.
    # One line per gate, naming it and its last line (M95/T95.15,
    # R-i-gates-4): the record said only "live: N live gate(s)", so a
    # skip `ci-verify --allow-skip` printed named neither the gate nor why.
    for s in "${skipped[@]}"; do
        ./scripts/requirement.sh --skipped "live/${s%%|*}" "${s#*|}" || exit $?
    done
fi
exit 0
