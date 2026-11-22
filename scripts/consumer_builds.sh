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
#   x11       `--no-default-features --features x11,software`: the
#             X11-only kiosk (M92/T92.20) -- one display server, the
#             software presenter, no clipboard;
#   wayland   `--no-default-features --features wayland,software`: its
#             mirror;
#   both      `--no-default-features --features x11,wayland,software`: both
#             display servers and nothing else, so the three are one
#             comparison;
#   gpu-only  `--no-default-features --features desktop,gpu`: the GPU-only
#             desktop (M92/T92.22) -- the default set without the software
#             presenter, with the GPU; read beside `gpu`, which has both;
#   gpu-only-vulkan  the same with `gpu-vulkan`, one GPU back end;
#   gpu-vulkan  `--features gpu-vulkan`: the default plus ONE GPU back end
#             (M92/T92.21), beside `gpu`, which is every native one.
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
#   latency   click to presented, `app.perf`'s `last.input_latency_ns`
#             (scripts/ui_check.py's quantity), CONSUMERS_CLICKS clicks a
#             launch (default 10) over eight launches, EVERY click kept:
#             median, p90 and max printed, the median and p90 judged.
#   first-frame  the Android row's first frame: `am start -W`'s TotalTime
#             of the release package, no agent, on the AVD
#             `fulgurite-mobile-drive`, CONSUMERS_LAUNCHES launches
#             (default 20), each after an install and a force-stop:
#             median, p90 and max printed, the median and p90 judged.
#             Exits 77 without the SDK, the image, an NDK, /dev/kvm,
#             cargo-apk, the target or the AVD (`just mobile-drive` makes
#             it). Not in the default list: name it.
#   build     wall time of a clean release build of `-p minimal` into an
#             empty target directory, three times.
#
# THE TIMING RULE (2026-11-22; docs/results-consumers.md, "The timing
# rule"): a timing is judged on its median and its 90th percentile
# (nearest rank), each against a ceiling set from the baseline commit
# re-measured BESIDE the commit judged, interleaved in one session: the
# median at the baseline's plus 10%, the p90 at the baseline's plus 25%.
# The maximum is printed and never judged. A judged figure over its
# ceiling fails the subcommand, by name. To measure a baseline beside
# this tree, launch by launch:
#
#   CONSUMERS_LATENCY_BESIDE=<an agent build of examples/minimal>
#   CONSUMERS_LATENCY_BESIDE_LAUNCHER=<that commit's scripts/live/launch.py>
#       (a build older than the window crate's `test-hooks` is refused by
#       this tree's launcher, which expects them of every agent build)
#   CONSUMERS_FIRST_FRAME_BESIDE=<a release mobile.apk>
#
# The beside build's figures are printed and not judged; with one, the
# ceilings are ITS median and p90 in this session plus the tolerances, and
# without one, the recorded ceilings below (taken in the session that set
# them, so a lone run is held to a session it did not share).
#
# `rss` and `latency` open windows: they need DISPLAY, and skip with 77
# without one. `latency`, `first-frame` and `build` are timings: each
# prints the load average beside its figures, and waits (up to
# CONSUMERS_QUIET_WAIT seconds, default 600) for a one-minute load under
# CONSUMERS_QUIET_LOAD (default 1.0) before it starts, then measures
# anyway and marks the figures LOADED.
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

# The ceilings of the two judged timings, set by the timing rule from the
# baseline commit re-measured beside the closing one on 2026-11-22
# (docs/results-consumers.md, "The timing rule", which owns the figures).
LATENCY_MEDIAN_CEILING=0.433      # ms
LATENCY_P90_CEILING=0.931         # ms
FIRST_FRAME_MEDIAN_CEILING=199     # ms
FIRST_FRAME_P90_CEILING=250        # ms

# stats FILE -> "n median p90 max": one sample a line. The median of an
# even count is the mean of the middle two; p90 is the nearest rank,
# ceil(0.9 n), so it is the maximum itself below ten samples.
stats() {
    sort -g "$1" | awk '{ v[NR] = $1 } END {
        n = NR; if (n == 0) { print 0, 0, 0, 0; exit }
        med = (n % 2) ? v[(n + 1) / 2] : (v[n / 2] + v[n / 2 + 1]) / 2
        k = int(0.9 * n); if (k < 0.9 * n) k++
        printf "%d %.3f %.3f %.3f\n", n, med, v[k], v[n] }'
}

# loads FILE -> "load MIN to MAX", and LOADED when any is at or over the bound.
loads() {
    sort -g "$1" | awk -v b="$QUIET_LOAD" '{ v[NR] = $1 } END {
        printf "load %s to %s%s", v[1], v[NR], (v[NR] >= b) ? ", LOADED" : "" }'
}

# judge WHAT QUANTITY VALUE CEILING UNIT -> prints the pair; 1 when over.
judge() {
    awk -v w="$1" -v q="$2" -v v="$3" -v c="$4" -v u="$5" 'BEGIN {
        v += 0; c += 0   # numbers, never strings: a string compares by its text
        if (v <= c) { printf "consumers: %s: %s %.3f %s / ceiling %.3f %s: holds\n", w, q, v, u, c, u; exit 0 }
        printf "consumers: %s: %s %.3f %s / ceiling %.3f %s: OVER, by %.3f %s (%+.1f%%)\n", w, q, v, u, c, u, v - c, u, (v - c) / c * 100
        exit 1 }'
}

# ceilings WHAT SAMPLES MEDIAN-CEILING P90-CEILING -> "median p90" to judge
# by: with a build beside, ITS figures in this session plus the tolerances
# (the rule applied where the load is shared); without one, the recorded.
ceilings() {
    local what=$1 s=$2 n med p90 max cm cp
    if [ ! -s "$s" ]; then echo "$3 $4"; return; fi
    read -r n med p90 max < <(stats "$s")
    read -r cm cp < <(awk -v m="$med" -v p="$p90" 'BEGIN { printf "%.3f %.3f\n", m * 1.10, p * 1.25 }')
    echo "consumers: $what: ceilings from the beside build, this session: median $cm (its $med + 10%), p90 $cp (its $p90 + 25%); recorded: $3 and $4" >&2
    echo "$cm $cp"
}

# report WHAT LABEL SAMPLES LOADS UNIT [MEDIAN-CEILING P90-CEILING]
# -> the three figures and the loads; with ceilings, the judgement, and 1
# when either judged figure is over.
report() {
    local what=$1 label=$2 s=$3 l=$4 unit=$5 n med p90 max rc=0
    read -r n med p90 max < <(stats "$s")
    printf 'consumers: %s: %s: %d samples: median %.3f %s, p90 %.3f %s, max %.3f %s (not judged); %s\n' \
        "$what" "$label" "$n" "$med" "$unit" "$p90" "$unit" "$max" "$unit" "$(loads "$l")"
    [ $# -ge 7 ] || return 0
    judge "$what, $label" median "$med" "$6" "$unit" || rc=1
    judge "$what, $label" p90 "$p90" "$7" "$unit" || rc=1
    return $rc
}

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
    local x w b v
    x=$(crates --no-default-features --features x11,software) || return 1
    w=$(crates --no-default-features --features wayland,software) || return 1
    b=$(crates --no-default-features --features x11,wayland,software) || return 1
    v=$(crates --features gpu-vulkan) || return 1
    echo "consumers: crates: x11 only $(wc -l <<<"$x"), wayland only $(wc -l <<<"$w"), both and no clipboard $(wc -l <<<"$b"), default with gpu-vulkan $(wc -l <<<"$v")"
    echo "consumers: in the x11-only graph: wayland/sctk $(grep -cE '^(wayland|smithay|sctk|calloop-wayland)' <<<"$x") / bound 0, x11 $(grep -cE '^(x11|xkbcommon-dl|xcursor)' <<<"$x"), drm $(grep -cE '^drm' <<<"$x"), tiny-skia $(grep -cE '^tiny-skia' <<<"$x")"
    echo "consumers: in the gpu-vulkan graph: glow/khronos-egl $(grep -cE '^(glow|khronos-egl) ' <<<"$v") / bound 0, ash $(grep -cE '^ash ' <<<"$v")"
    # T92.22: the GPU-only desktop, beside the gpu build that keeps the
    # software presenter.
    local go gv
    go=$(crates --no-default-features --features desktop,gpu) || return 1
    gv=$(crates --no-default-features --features desktop,gpu-vulkan) || return 1
    echo "consumers: crates: gpu-only $(wc -l <<<"$go") (gpu, with the software presenter: $(wc -l <<<"$g")), gpu-only with gpu-vulkan $(wc -l <<<"$gv")"
    echo "consumers: in the gpu-only graph: softbuffer $(grep -cE '^softbuffer ' <<<"$go") / bound 0 (the gpu graph: $(grep -cE '^softbuffer ' <<<"$g")), wgpu crates $(grep -cE '^wgpu' <<<"$go")"
}

cmd_size() {
    build default || return 1
    build gpu --features gpu || return 1
    echo "consumers: .text: default $(text "$OUT/minimal-default") B, gpu $(text "$OUT/minimal-gpu") B (release profile, built alone)"
    build x11 --no-default-features --features x11,software || return 1
    build wayland --no-default-features --features wayland,software || return 1
    build both --no-default-features --features x11,wayland,software || return 1
    build gpu-vulkan --features gpu-vulkan || return 1
    echo "consumers: .text: x11 only $(text "$OUT/minimal-x11") B, wayland only $(text "$OUT/minimal-wayland") B, both and no clipboard $(text "$OUT/minimal-both") B, default with gpu-vulkan $(text "$OUT/minimal-gpu-vulkan") B"
    # T92.22: the GPU-only desktop, each beside the build that keeps the
    # software presenter.
    build gpu-only --no-default-features --features desktop,gpu || return 1
    build gpu-only-vulkan --no-default-features --features desktop,gpu-vulkan || return 1
    echo "consumers: .text: gpu-only $(text "$OUT/minimal-gpu-only") B (gpu, with the software presenter: $(text "$OUT/minimal-gpu") B, so the presenter is $(( $(text "$OUT/minimal-gpu") - $(text "$OUT/minimal-gpu-only") )) B); gpu-only with gpu-vulkan $(text "$OUT/minimal-gpu-only-vulkan") B (with the presenter: $(text "$OUT/minimal-gpu-vulkan") B)"
    # What the decorations cost (in the default since the owner's decision
    # of 2026-11-20), and what softbuffer's KMS presenter would add.
    build nocsd --no-default-features --features software,fulgurite-winit/clipboard,fulgurite-winit/x11-dlopen,fulgurite-winit/wayland-dlopen || return 1
    build kms --features fulgurite-winit/kms || return 1
    echo "consumers: .text: the default without wayland-csd-adwaita $(text "$OUT/minimal-nocsd") B, so the decorations are +$(( $(text "$OUT/minimal-default") - $(text "$OUT/minimal-nocsd") )) B; kms over the default +$(( $(text "$OUT/minimal-kms") - $(text "$OUT/minimal-default") )) B (the default set before T92.20)"
}

need_display() {
    $LAUNCH --display-only || exit $?
}

# rss_leg LEG EXE WANT-BACKEND-REGEX [K=V] -> prints `rss: LEG <kB>` x3
rss_leg() {
    local leg=$1 exe=$2 want=$3 env=${4:-} run line kb vals=()
    for run in 1 2 3; do
        # shellcheck disable=SC2086
        # `--shipping` (M92/T92.25): these are consumers' builds, without
        # the window crate's `test-hooks`, so the launcher sets none of the
        # six and the window is not placed. Run it under a nested server.
        kb=$($LAUNCH --leg "rss-$leg-$run" --exe "$exe" ${env:+--env "$env"} --no-agent --shipping --settle 4 \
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
    [ -x "$OUT/minimal-default" ] && [ -x "$OUT/minimal-gpu" ] && [ -x "$OUT/minimal-x11" ] && [ -x "$OUT/minimal-kms" ] && [ -x "$OUT/minimal-gpu-only" ] || cmd_size || return 1
    rss_leg default "$OUT/minimal-default" '^fulgurite: software' || return 1
    rss_leg x11-only "$OUT/minimal-x11" '^fulgurite: software' || return 1
    # The default set before T92.20 is today's default with `kms` (the
    # decorations are back in the default since 2026-11-20); `size` builds
    # it as `minimal-kms`. Until T92.100 this leg named `minimal-before`,
    # which `size` stopped building with that decision, so `rss` failed.
    rss_leg default-before-T92.20 "$OUT/minimal-kms" '^fulgurite: software' || return 1
    rss_leg gpu-forced-software "$OUT/minimal-gpu" '^fulgurite: software' FULGURITE_BACKEND=software || return 1
    # The reference GPU or nothing: a software rasteriser's timing or
    # footprint is not the GPU's.
    if ! nvidia-smi >/dev/null 2>&1; then
        echo "consumers: rss gpu, and rss gpu-only: NOT MEASURED -- nvidia-smi fails, so the reference GPU's driver is not loaded; a software Vulkan adapter is not recorded in its place"
    else
        rss_leg gpu "$OUT/minimal-gpu" '^fulgurite: gpu \(' FULGURITE_BACKEND=gpu || return 1
        # T92.22: the GPU-only build has no software canvas to be forced
        # onto, so its only reading is this one, beside `gpu` above.
        rss_leg gpu-only "$OUT/minimal-gpu-only" '^fulgurite: gpu \(' FULGURITE_BACKEND=gpu || return 1
        if grep -qiE 'llvmpipe|lavapipe|swiftshader' target/live/consumers-rss-gpu-1.log; then
            echo "consumers: rss gpu: NOT MEASURED -- the adapter above is a software rasteriser; discard that line"
        fi
    fi
}

# latency_launch SIDE EXE LAUNCHER RUN -> appends the launch's clicks to
# $OUT/latency-SIDE.samples and the load before it to $OUT/latency-SIDE.loads
latency_launch() {
    local side=$1 exe=$2 launcher=$3 run=$4 out l
    l=$(load1)
    out=$(python3 "$launcher" --script consumers --leg "latency-$side-$run" --exe "$exe" --expect-strategy Boundaries \
        -- python3 "$PWD/scripts/consumer_latency.py") \
        || { echo "$out"; echo "consumers: latency launch $run of $side failed" >&2; return 1; }
    echo "consumers: latency $side $run (load $l): $(grep -E '^latency: ' <<<"$out")"
    sed -nE 's/^latency: .*\[([^]]*)\].*/\1/p' <<<"$out" | tr ',' '\n' | tr -d ' ' \
        | grep -E '^[0-9.]+$' >>"$OUT/latency-$side.samples"
    echo "$l" >>"$OUT/latency-$side.loads"
}

cmd_latency() {
    need_display
    build agent --features fulgurite-winit/agent,fulgurite-widgets/observe || return 1
    local beside=${CONSUMERS_LATENCY_BESIDE:-} launcher=${CONSUMERS_LATENCY_BESIDE_LAUNCHER:-scripts/live/launch.py}
    [ -z "$beside" ] || [ -x "$beside" ] \
        || { echo "consumers: CONSUMERS_LATENCY_BESIDE=$beside is not an executable" >&2; return 1; }
    rm -f "$OUT"/latency-*.samples "$OUT"/latency-*.loads
    wait_quiet
    local run
    for run in 1 2 3 4 5 6 7 8; do
        if [ -n "$beside" ]; then latency_launch beside "$beside" "$launcher" "$run" || return 1; fi
        latency_launch tree "$OUT/minimal-agent" scripts/live/launch.py "$run" || return 1
    done
    local what="latency, click to presented, ${CONSUMERS_CLICKS:-10} clicks a launch, 8 launches"
    [ -z "$beside" ] || report "$what" "beside ($beside)" "$OUT/latency-beside.samples" "$OUT/latency-beside.loads" ms
    local cm cp
    read -r cm cp < <(ceilings "$what" "$OUT/latency-beside.samples" "$LATENCY_MEDIAN_CEILING" "$LATENCY_P90_CEILING")
    report "$what" "this tree" "$OUT/latency-tree.samples" "$OUT/latency-tree.loads" ms "$cm" "$cp"
}

# --- first-frame: the Android row, by T92.50's method -------------------
cmd_first_frame() {
    local sdk adb emulator img ndk why="" target=x86_64-linux-android pkg=dev.fulgurite.mobile
    local console=5580 serial=emulator-5580
    sdk=${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/Android/Sdk}}
    adb=$sdk/platform-tools/adb emulator=$sdk/emulator/emulator
    img=$sdk/system-images/android-34/google_apis/x86_64
    ndk=${ANDROID_NDK_ROOT:-$(ls -d "$sdk"/ndk/*/ 2>/dev/null | sort -V | tail -1)}; ndk=${ndk%/}
    [ -x "$adb" ] || why="no adb under $sdk/platform-tools"
    [ -n "$why" ] || [ -x "$emulator" ] || why="no emulator under $sdk/emulator"
    [ -n "$why" ] || [ -f "$img/system.img" ] || why="no system image android-34;google_apis;x86_64 under $sdk"
    [ -n "$why" ] || { [ -n "$ndk" ] && [ -d "$ndk" ]; } || why="no NDK under $sdk/ndk"
    [ -n "$why" ] || { [ -r /dev/kvm ] && [ -w /dev/kvm ]; } || why="/dev/kvm is missing or not usable by this user"
    [ -n "$why" ] || cargo apk --help >/dev/null 2>&1 || why="no cargo-apk (cargo install cargo-apk)"
    [ -n "$why" ] || rustup target list --installed 2>/dev/null | grep -qx "$target" || why="the Rust target $target is not installed"
    [ -n "$why" ] || "$emulator" -list-avds 2>/dev/null | grep -qx fulgurite-mobile-drive \
        || why="no AVD fulgurite-mobile-drive (\`just mobile-drive\` creates it)"
    if [ -n "$why" ]; then echo "consumers: first-frame: skip -- $why"; exit 77; fi
    if (exec 3<>"/dev/tcp/127.0.0.1/$console") 2>/dev/null; then
        echo "consumers: first-frame: console port $console is in use: another emulator is running there" >&2; return 1
    fi
    local beside=${CONSUMERS_FIRST_FRAME_BESIDE:-} launches=${CONSUMERS_LAUNCHES:-20}
    [ -z "$beside" ] || [ -f "$beside" ] \
        || { echo "consumers: CONSUMERS_FIRST_FRAME_BESIDE=$beside is not a file" >&2; return 1; }

    # The package T92.50 measured: release, no agent, signed with the debug key.
    ( unset ANDROID_SDK_ROOT; export ANDROID_HOME=$sdk ANDROID_NDK_ROOT=$ndk
      CARGO_APK_RELEASE_KEYSTORE=$HOME/.android/debug.keystore CARGO_APK_RELEASE_KEYSTORE_PASSWORD=android \
          cargo apk build -q -p mobile --lib --release --target "$target" >"$OUT/first-frame-build.log" 2>&1 ) \
        || { tail -20 "$OUT/first-frame-build.log" >&2; echo "consumers: first-frame: cargo apk build failed" >&2; return 1; }
    cp target/release/apk/mobile.apk "$OUT/mobile-release.apk" || return 1
    echo "consumers: first-frame: packaged $OUT/mobile-release.apk ($(stat -c %s "$OUT/mobile-release.apk") B)"

    wait_quiet
    # An adb server on a port of its own, and an emulator on a console port
    # of its own; both stopped on every exit, each by its exact pid.
    export ANDROID_ADB_SERVER_PORT=${MOBILE_ADB_PORT:-5157}
    FF_EMU=""; FF_ADB=""; FF_ADBBIN=$adb; FF_SERIAL=$serial
    ff_cleanup() {
        local kids k
        if [ -n "$FF_EMU" ] && kill -0 "$FF_EMU" 2>/dev/null; then
            kids=$(pgrep -P "$FF_EMU" 2>/dev/null || true)
            timeout 20 "$FF_ADBBIN" -s "$FF_SERIAL" emu kill >/dev/null 2>&1 || true
            for _ in $(seq 1 40); do kill -0 "$FF_EMU" 2>/dev/null || break; sleep 0.25; done
            kill -0 "$FF_EMU" 2>/dev/null && kill "$FF_EMU" 2>/dev/null
            for k in $kids; do kill "$k" 2>/dev/null || true; done
            echo "consumers: first-frame: emulator $FF_EMU stopped"
        fi
        timeout 20 "$FF_ADBBIN" kill-server >/dev/null 2>&1 || true
        if [ -n "$FF_ADB" ] && kill -0 "$FF_ADB" 2>/dev/null; then kill "$FF_ADB" 2>/dev/null || true; fi
        FF_EMU=""; FF_ADB=""
    }
    trap ff_cleanup EXIT
    "$emulator" -avd fulgurite-mobile-drive -port "$console" -no-window -no-audio -no-snapshot -no-boot-anim \
        -gpu swiftshader_indirect -no-metrics >"$OUT/first-frame-emulator.log" 2>&1 &
    FF_EMU=$!
    timeout 30 "$adb" start-server >/dev/null 2>&1 || { echo "consumers: first-frame: adb could not start its server" >&2; return 1; }
    # The server daemonises, so its pid is read from the port it listens on.
    FF_ADB=$(ss -Hltnp "sport = :$ANDROID_ADB_SERVER_PORT" 2>/dev/null | grep -oE 'pid=[0-9]+' | head -1 | cut -d= -f2)
    echo "consumers: first-frame: emulator pid $FF_EMU on $serial, adb server pid ${FF_ADB:-unknown} on port $ANDROID_ADB_SERVER_PORT"
    a() { timeout 120 "$adb" -s "$serial" "$@"; }
    local i booted=""
    for i in $(seq 1 240); do
        kill -0 "$FF_EMU" 2>/dev/null || { echo "consumers: first-frame: the emulator exited while booting" >&2; return 1; }
        [ "$(timeout 5 "$adb" -s "$serial" shell getprop sys.boot_completed 2>/dev/null | tr -d '\r')" = 1 ] && { booted=$i; break; }
        sleep 1
    done
    [ -n "$booted" ] || { echo "consumers: first-frame: not booted after 240 s" >&2; return 1; }
    # Settled: no configuration change for 6 s (scripts/mobile_drive.sh says why).
    local last=-1 quiet=0 n
    for _ in $(seq 1 120); do
        n=$(timeout 10 "$adb" -s "$serial" logcat -d -b events 2>/dev/null | grep -c 'configuration_changed')
        if [ "$n" = "$last" ]; then quiet=$((quiet + 1)); else quiet=0; last=$n; fi
        [ "$quiet" -ge 6 ] && break
        sleep 1
    done
    [ "$quiet" -ge 6 ] || { echo "consumers: first-frame: the system was still changing configuration after 120 s" >&2; return 1; }
    echo "consumers: first-frame: booted in about ${booted} s, settled"

    rm -f "$OUT"/first-frame-*.samples "$OUT"/first-frame-*.loads
    # One launch: install (so an interleaved run and a lone one launch the
    # same way), force-stop, 2 s, `am start -W`. TotalTime is the system's
    # time from the launch to the window's first drawn frame.
    ff_launch() {
        local side=$1 apk=$2 run=$3 l out t
        a install --no-incremental -r "$apk" >/dev/null || { echo "consumers: first-frame: install of $apk failed" >&2; return 1; }
        a shell am force-stop "$pkg"
        sleep 2
        l=$(load1)
        out=$(a shell am start -W -n "$pkg/android.app.NativeActivity" | tr -d '\r')
        t=$(sed -nE 's/^TotalTime: ([0-9]+)$/\1/p' <<<"$out")
        if ! grep -qx 'Status: ok' <<<"$out" || [ -z "$t" ]; then
            echo "$out"; echo "consumers: first-frame: launch $run of $side reported no first frame" >&2; return 1
        fi
        echo "consumers: first-frame $side $run (load $l): TotalTime $t ms"
        echo "$t" >>"$OUT/first-frame-$side.samples"
        echo "$l" >>"$OUT/first-frame-$side.loads"
    }
    local run rc=0
    for run in $(seq 1 "$launches"); do
        if [ -n "$beside" ]; then ff_launch beside "$beside" "$run" || return 1; fi
        ff_launch tree "$OUT/mobile-release.apk" "$run" || return 1
    done
    a shell am force-stop "$pkg"
    ff_cleanup; trap - EXIT
    local what="first frame, am start -W TotalTime, $launches launches"
    [ -z "$beside" ] || report "$what" "beside ($beside)" "$OUT/first-frame-beside.samples" "$OUT/first-frame-beside.loads" ms
    local cm cp
    read -r cm cp < <(ceilings "$what" "$OUT/first-frame-beside.samples" "$FIRST_FRAME_MEDIAN_CEILING" "$FIRST_FRAME_P90_CEILING")
    report "$what" "this tree" "$OUT/first-frame-tree.samples" "$OUT/first-frame-tree.loads" ms "$cm" "$cp" || rc=1
    return $rc
}

# build_leg NAME [cargo args] -- three clean release builds of that set
build_leg() {
    local name=$1 run t0 t1 dir vals=()
    shift
    for run in 1 2 3; do
        wait_quiet
        dir=$(mktemp -d "${TMPDIR:-/tmp}/consumers-build.XXXXXX")
        t0=$(date +%s.%N)
        CARGO_TARGET_DIR=$dir cargo build --release -q -p minimal "$@" || { rm -rf "$dir"; return 1; }
        t1=$(date +%s.%N)
        rm -rf "$dir"
        vals+=("$(awk -v a="$t0" -v b="$t1" 'BEGIN { printf "%.1f", b - a }')")
        echo "consumers: clean build $name $run: ${vals[-1]} s (load $(load1) after)"
    done
    printf '%s\n' "${vals[@]}" | sort -n | awk -v n="$(nproc)" -v name="$name" \
        '{ v[NR] = $1 } END { printf "consumers: clean build %s: release, -p minimal, empty target dir, %d jobs: min %.1f s, median %.1f s, max %.1f s\n", name, n, v[1], v[2], v[NR] }'
}

cmd_build() {
    build_leg default || return 1
    build_leg x11-only --no-default-features --features x11,software || return 1
    build_leg wayland-only --no-default-features --features wayland,software || return 1
    build_leg both --no-default-features --features x11,wayland,software || return 1
}

rc=0
for c in ${*:-count size rss latency build}; do
    case $c in
        count|size|rss|latency|build) "cmd_$c" || rc=1 ;;
        first-frame) cmd_first_frame || rc=1 ;;
        *) echo "consumers: unknown subcommand '$c' (count size rss latency first-frame build)" >&2; exit 2 ;;
    esac
done
exit "$rc"
