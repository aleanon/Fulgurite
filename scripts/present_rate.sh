#!/usr/bin/env bash
# M91/T91.41's gate (R-winit-5, D7): a tick-driven animation presents about
# once per display interval. examples/showcase on its Spinner entry, once on
# the software backend (R-winit-5: softbuffer is not vsynced) and once on
# the GPU's (R-close-7, M91/T91.85: a swapchain's FIFO waits only for
# vblanks the server sends, and Xephyr sends none).
# scripts/present_rate.py prints, per leg,
#
#   presents per second R (bound B = 1.25 x the display rate D)
#
# **Each leg runs a single-backend build** (M92/T92.22,
# docs/plan-goal-fixes-d06e7bec.md): the software leg the showcase with
# the software presenter and no GPU code, the GPU leg the showcase with the
# GPU and no softbuffer. Both builds are shown to be what they are by their
# symbols before either runs. A third leg is the refusal: the GPU-only
# build asked for the software canvas has no backend to give, so it opens
# no window, says why and exits non-zero.
#
# Needs a display; skips with exit 77 without one (M43 §2). The GPU leg
# skips with 77 when no adapter opens (the GPU-only build has nothing to
# fall back to, so its window does not open), and a
# skip fails unless FULGURITE_ALLOW_SKIP=1. Launched through scripts/live/launch.py
# (M42/T42.2). On a private Xephyr display when Xephyr exists, as
# scripts/motion_present.sh is, so nothing lands on the user's screen.
set -euo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"
LAUNCH="python3 scripts/live/launch.py --script present-rate"
$LAUNCH --display-only || exit $?

if command -v Xephyr >/dev/null; then
    for n in $(seq 71 99); do [ -e /tmp/.X11-unix/X$n ] || break; done
    . scripts/drive_window.sh
    at=""
    [ -n "${FULGURITE_WINDOW_POS:-}" ] && at="+${FULGURITE_WINDOW_POS%,*}+${FULGURITE_WINDOW_POS#*,}"
    mkdir -p target/live
    Xephyr :$n -screen "1280x900$at" -ac -nolisten tcp >target/live/present-rate-xephyr.log 2>&1 &
    xephyr=$!
    trap 'kill $xephyr 2>/dev/null || true' EXIT
    for _ in $(seq 50); do [ -e /tmp/.X11-unix/X$n ] && break; sleep 0.1; done
    [ -e /tmp/.X11-unix/X$n ] || { echo "present-rate: Xephyr :$n did not start"; exit 1; }
    export DISPLAY=:$n
    unset WAYLAND_DISPLAY
    export FULGURITE_WINDOW_POS=
    echo "present-rate: on a private Xephyr display :$n"
fi

# Two builds, one backend each (M92/T92.22). The software one is the
# showcase's default set; the GPU one leaves the showcase's `software`
# (and `a11y`) out and names `gpu`. Each is copied out, because both write
# target/release/showcase.
mkdir -p target/live
cargo build --release -q -p showcase --features agent
cp target/release/showcase target/live/showcase-software-only
cargo build --release -q -p showcase --no-default-features --features agent,gpu
cp target/release/showcase target/live/showcase-gpu-only
# The setup, asserted: each binary holds its own backend's symbols and
# none of the other's.
sym() { nm -C "$1" 2>/dev/null | grep -cE "$2" || true; }
s_soft=$(sym target/live/showcase-software-only '(^|[ <(&*,])softbuffer::')
g_soft=$(sym target/live/showcase-gpu-only '(^|[ <(&*,])softbuffer::')
s_gpu=$(sym target/live/showcase-software-only 'fulgurite_wgpu::')
g_gpu=$(sym target/live/showcase-gpu-only 'fulgurite_wgpu::')
echo "present-rate: softbuffer:: symbols: software-only build $s_soft (must not be 0), GPU-only build $g_soft / bound 0"
echo "present-rate: fulgurite_wgpu:: symbols: GPU-only build $g_gpu (must not be 0), software-only build $s_gpu / bound 0"
[ "$s_soft" -gt 0 ] && [ "$g_soft" -eq 0 ] && [ "$g_gpu" -gt 0 ] && [ "$s_gpu" -eq 0 ] \
    || { echo "present-rate: FAIL -- the two builds are not one backend each"; exit 1; }
# The Spinner entry, by name, from the binary (as the drives do, M83b).
entry=$(target/live/showcase-software-only --entries | awk -F'\t' '$1 == "Spinner" { print NR - 1; exit }')
[ -n "$entry" ] || { echo "present-rate: the showcase has no Spinner entry"; exit 1; }

echo "== software =="
$LAUNCH --leg software --exe target/live/showcase-software-only --arg "$entry" \
    --expect-strategy Boundaries \
    -- python3 scripts/present_rate.py {port} software

# The refusal (T92.22): no `software` feature, and the software canvas
# asked for. `run` returns its error, the showcase exits 1, and the line on
# stderr names the feature. Before the GPU leg, so it runs where no adapter
# exists too.
echo "== gpu-only build, software asked for =="
# (The showcase serves its default address when none is given; a free
# port, so a window already on that one cannot turn this exit into a 3.)
free=$(python3 -c 'import socket; s = socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])')
$LAUNCH --leg refusal --exe target/live/showcase-gpu-only --arg "$entry" --no-agent \
    --env FULGURITE_BACKEND=software --env "FULGURITE_AGENT_ADDR=127.0.0.1:$free" \
    --stop wait --timeout 30 --expect-exit 1
line=$(grep -m1 'no backend for the window' target/live/present-rate-refusal.log || true)
echo "present-rate [refusal]: the line that says why: '${line:-absent}'"
grep -q 'built without the `software` feature' <<<"$line" \
    || { echo "present-rate: FAIL -- a GPU-only build asked for the software canvas must say it has no \`software\` feature"; exit 1; }

echo "== gpu =="
set +e
$LAUNCH --leg gpu --exe target/live/showcase-gpu-only --arg "$entry" \
    --env FULGURITE_BACKEND=gpu --expect-strategy Boundaries \
    -- python3 scripts/present_rate.py {port} gpu
rc=$?
set -e
if [ "$rc" -ne 0 ]; then
    # No adapter, and nothing to fall back to: the window did not open.
    # scripts/gpu_skip.sh decides (M96, R-j-close-1): a pipeline or surface
    # the window could not make is a failure, though the same line follows.
    v=0; why=$(scripts/gpu_skip.sh target/live/present-rate-gpu.log "$rc") || v=$?
    if [ "$v" = 77 ]; then
        echo "present-rate [gpu]: NOT MEASURED -- the GPU-only build has no fallback: $why"
        exit 77
    fi
    echo "present-rate [gpu]: $why"
    exit "$v"
fi
echo "present-rate: both backends, one build each, and the refusal"
