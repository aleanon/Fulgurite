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
ROOTDIR=$PWD

# --- lanes (M103/T103.4, docs/plan-ci-time-m103.md) ----------------------------
#
# FULGURITE_LIVE_LANES=N (`scripts/ci.sh` sets 4, Q3) runs the scripts in N
# lanes at once. Lane 0 is this tree on this DISPLAY. Lane k > 0 is:
#   - a copy of the tree in target/live-lanes/<k>: the tracked and
#     untracked unignored files, synced as the selftest copy is (content
#     compared, an unchanged file keeps its mtime, so its own target/ stays
#     warm). A lane has its own target/ because every live script runs what
#     it built from a fixed `target/debug` or `target/release` path, and
#     two lanes building one package with other features would swap the
#     binary under each other;
#   - a private Xephyr nested in this DISPLAY, so no lane adds a window to
#     the desktop, started here and stopped when the lanes end.
# Each script is one job, and `widget-drive` is one job per leg
# (FULGURITE_DRIVE_LEGS, its legs read from widget_drive.sh). Jobs go to
# lanes longest first, by the seconds each took at 46f396a9 (WEIGHT), so
# the same lane builds the same binaries run after run. Ports come from
# the kernel, or from a disjoint slice of FULGURITE_LIVE_PORT_RANGE per lane.
# `mobile-drive` is the one job that boots the emulator, so no two boot at
# once; a second job that boots one must share its lane.
# The report keeps the list's order; the job's lane is on its line.
lanes=${FULGURITE_LIVE_LANES:-1}
[[ $lanes =~ ^[1-9][0-9]?$ ]] || { echo "live: FULGURITE_LIVE_LANES=$lanes: want a count from 1 to 99" >&2; exit 2; }
declare -A WEIGHT=(
    [live-gate]=6 [live-gate-x11]=5 [live-gate-wayland]=5 [renderer-seam]=1 [wake-gate]=1
    [tasks-drive]=51 [panic-drive]=10 [windows-drive]=31 [motion-present]=48 [present-rate]=20
    [resize-cost]=44 [agent-drive]=2 [widget-drive]=406 [hot-window-drive]=72 [gpu-parity]=33
    [resume-drive]=43 [device-lost]=6 [windows-rss]=49 [shader-drive]=38 [idle-count]=138
    [a11y-drive]=27 [consumers-rss]=74 [tray-drive]=1 [mobile-drive]=60
)
jname=(); jcmd=(); jenv=(); jw=()
for entry in "${ALL[@]}"; do
    name=${entry%%|*}; cmd=${entry#*|}
    if [ "${#want[@]}" -gt 0 ] && ! printf '%s\n' "${want[@]}" | grep -qx "$name"; then
        continue
    fi
    if [ "$lanes" -gt 1 ] && [ "$name" = widget-drive ]; then
        legs=$(sed -n 's/^ALL_LEGS="\(.*\)"$/\1/p' scripts/widget_drive.sh)
        [ -n "$legs" ] || { echo "live: no ALL_LEGS line in scripts/widget_drive.sh" >&2; exit 2; }
        set -- $legs
        for leg in "$@"; do
            jname+=("$name[$leg]"); jcmd+=("$cmd"); jenv+=("FULGURITE_DRIVE_LEGS=$leg")
            jw+=($(( ${WEIGHT[$name]:-30} / $# + 1 )))
        done
        continue
    fi
    jname+=("$name"); jcmd+=("$cmd"); jenv+=(""); jw+=("${WEIGHT[$name]:-30}")
done
n=${#jname[@]}
[ "$n" -gt 0 ] || { echo "live: no such script: ${want[*]}" >&2; exit 2; }

run_job() { # INDEX: runs it here, writes its result line to stdout
    local i=$1 log t0 rc secs last
    log="$ROOTDIR/$LOGS/${jname[$i]//[^A-Za-z0-9+._-]/_}.log"
    t0=$(date +%s)
    if [ -n "${jenv[$i]}" ]; then
        env "${jenv[$i]}" ${jcmd[$i]} >"$log" 2>&1 </dev/null
    else
        ${jcmd[$i]} >"$log" 2>&1 </dev/null
    fi
    rc=$?
    secs=$(( $(date +%s) - t0 ))
    last=$(grep -v '^[[:space:]]*$' "$log" | tail -1 | cut -c1-160)
    printf '%s\t%s\t%s\t%s\t%s\n' "$i" "$rc" "$secs" "$log" "$last"
}

res=$(mktemp -d); xephyrs=()
cleanup() { local p; for p in "${xephyrs[@]}"; do kill "$p" 2>/dev/null; done; rm -rf "$res"; }
trap cleanup EXIT
lane_of=()
if [ "$lanes" -eq 1 ]; then
    for i in "${!jname[@]}"; do lane_of[$i]=0; run_job "$i" >> "$res/0"; done
else
    [ -n "${DISPLAY:-}" ] || { echo "live: FULGURITE_LIVE_LANES=$lanes needs a DISPLAY to nest its lanes' displays in" >&2; exit 2; }
    command -v Xephyr >/dev/null || { echo "live: FULGURITE_LIVE_LANES=$lanes needs Xephyr" >&2; exit 2; }
    # Longest first, each to the lane with the least so far (ties to the
    # lowest lane), so the plan is the same for the same list.
    mapfile -t order < <(for i in "${!jname[@]}"; do printf '%s\t%s\n' "${jw[$i]}" "$i"; done | sort -s -t$'\t' -k1,1nr | cut -f2)
    load=(); for ((k = 0; k < lanes; k++)); do load[$k]=0; done
    for i in "${order[@]}"; do
        best=0; for ((k = 1; k < lanes; k++)); do [ "${load[$k]}" -lt "${load[$best]}" ] && best=$k; done
        lane_of[$i]=$best; load[$best]=$(( ${load[$best]} + ${jw[$i]} ))
    done
    if [ -n "${FULGURITE_LIVE_PORT_RANGE:-}" ]; then
        lo=${FULGURITE_LIVE_PORT_RANGE%-*}; hi=${FULGURITE_LIVE_PORT_RANGE#*-}
        per=$(( (hi - lo + 1) / lanes ))
        [ "$per" -ge 4 ] || { echo "live: FULGURITE_LIVE_PORT_RANGE=$FULGURITE_LIVE_PORT_RANGE: under 4 ports for each of $lanes lanes" >&2; exit 2; }
    fi
    # Xephyr's own window, in the parent display: placed as every live
    # window is (scripts/drive_window.sh), which inside CI's Xephyr is nowhere.
    at=$( . scripts/drive_window.sh; [ -n "${FULGURITE_WINDOW_POS:-}" ] && echo "+${FULGURITE_WINDOW_POS%,*}+${FULGURITE_WINDOW_POS#*,}" )
    disp=("$DISPLAY"); root=("$ROOTDIR")
    git ls-files -co --exclude-standard -z | sort -z > "$res/want" \
        || { echo "live: lanes copy the tree from git, and $ROOTDIR is not a git tree" >&2; exit 2; }
    for ((k = 1; k < lanes; k++)); do
        dst="$ROOTDIR/target/live-lanes/$k"; mkdir -p "$dst"
        if [ -f "$dst.have" ]; then comm -z -13 "$res/want" "$dst.have" | ( cd "$dst" && xargs -0 -r rm -f -- ); fi
        rsync -rlpD --checksum --from0 --files-from="$res/want" --ignore-missing-args ./ "$dst/" \
            || { echo "live: could not sync lane $k's copy" >&2; exit 2; }
        cp "$res/want" "$dst.have"
        root[$k]=$dst
        started=""
        # A display is taken while its lock file names a live process; a
        # socket alone is a dead server's, which a new one replaces. So a
        # display is up when its lock file names the Xephyr started here.
        for d in $(seq 74 99); do
            if [ -e "/tmp/.X$d-lock" ]; then
                kill -0 "$(tr -dc 0-9 < "/tmp/.X$d-lock")" 2>/dev/null && continue
            fi
            Xephyr ":$d" -screen "1920x1200$at" -ac -nolisten tcp >"$LOGS/lane-$k-xephyr.log" 2>&1 &
            p=$!
            for _ in $(seq 100); do
                [ "$( { tr -dc 0-9 < "/tmp/.X$d-lock"; } 2>/dev/null)" = "$p" ] && [ -S "/tmp/.X11-unix/X$d" ] && break
                kill -0 "$p" 2>/dev/null || break; sleep 0.1
            done
            if [ "$( { tr -dc 0-9 < "/tmp/.X$d-lock"; } 2>/dev/null)" = "$p" ] && kill -0 "$p" 2>/dev/null; then
                started=":$d"; xephyrs+=("$p"); break
            fi
            kill "$p" 2>/dev/null; wait "$p" 2>/dev/null
        done
        [ -n "$started" ] || { echo "live: lane $k: no Xephyr display started in :74-:99 (log $LOGS/lane-$k-xephyr.log)" >&2; exit 2; }
        disp[$k]=$started
    done
    echo "live: $n jobs in $lanes lanes: $(for ((k = 0; k < lanes; k++)); do printf '%s on %s (%s s planned)  ' "$k" "${disp[$k]}" "${load[$k]}"; done)"
    lanepids=()
    for ((k = 0; k < lanes; k++)); do
        (
            cd "${root[$k]}" || exit 2
            export DISPLAY="${disp[$k]}"
            [ "$k" -eq 0 ] || export FULGURITE_WINDOW_POS=
            if [ -n "${FULGURITE_LIVE_PORT_RANGE:-}" ]; then
                export FULGURITE_LIVE_PORT_RANGE="$(( lo + k * per ))-$(( lo + (k + 1) * per - 1 ))"
            fi
            for i in "${!jname[@]}"; do
                [ "${lane_of[$i]}" -eq "$k" ] && run_job "$i" >> "$res/$k"
            done
        ) &
        lanepids+=($!)
    done
    # The lanes only: a bare `wait` also waits for the Xephyrs, which run
    # until cleanup stops them, so it never returned.
    wait "${lanepids[@]}"
fi

pass=0; fail=0; skip=0
skipped=()
declare -A got=()
for f in "$res"/[0-9]*; do
    [ -f "$f" ] || continue
    while IFS=$'\t' read -r i rc secs log last; do got[$i]="$rc"$'\t'"$secs"$'\t'"$log"$'\t'"$last"; done < "$f"
done
for i in "${!jname[@]}"; do
    name=${jname[$i]}; at_lane=""
    [ "$lanes" -gt 1 ] && at_lane=", lane ${lane_of[$i]}"
    if [ -z "${got[$i]:-}" ]; then
        fail=$((fail + 1)); echo "$name: FAIL -- its lane reported nothing$at_lane"; continue
    fi
    IFS=$'\t' read -r rc secs log last <<<"${got[$i]}"
    case $rc in
        0)  pass=$((pass + 1)); echo "$name: pass (${secs} s$at_lane)" ;;
        77) skip=$((skip + 1)); skipped+=("$name|${last:-no reason printed}")
            echo "$name: skip(77) -- ${last:-no reason printed}" ;;
        *)  fail=$((fail + 1)); echo "$name: FAIL (exit $rc, ${secs} s$at_lane) -- ${last:-no output} (log $log)" ;;
    esac
done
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
