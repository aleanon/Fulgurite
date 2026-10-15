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
# Needs a display; skips with exit 77 without one (M43 §2). The GPU leg
# skips with 77 when the window falls back to software (no adapter), and a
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

# `gpu` too: without it the binary cannot make a GPU backend, and the gpu
# leg falls back to software whatever the display offers (M91/T91.41, the
# first build line here). The software leg forces software by
# FULGURITE_BACKEND, so one binary serves both.
cargo build --release -q -p showcase --features agent,gpu
# The Spinner entry, by name, from the binary (as the drives do, M83b).
entry=$(target/release/showcase --entries | awk -F'\t' '$1 == "Spinner" { print NR - 1; exit }')
[ -n "$entry" ] || { echo "present-rate: the showcase has no Spinner entry"; exit 1; }
for backend in software gpu; do
    echo "== $backend =="
    $LAUNCH --leg "$backend" --exe target/release/showcase --arg "$entry" \
        --env "FULGURITE_BACKEND=$backend" --expect-strategy Boundaries \
        -- python3 scripts/present_rate.py {port} "$backend"
done
echo "present-rate: both backends"
