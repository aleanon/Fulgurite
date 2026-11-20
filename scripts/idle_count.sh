#!/usr/bin/env bash
# M47/T47.8: the Idle section of docs/results-frame-cost.md -- what a still
# window and a window with a 120 ms timer cost over SECONDS (default 60),
# in frames, wakes, context switches and threads. See scripts/idle_count.py.
# M89/T89.6 adds the daemon leg (K89d, docs/plan-windows.md): examples/daemon,
# no window, idle with no deadline and with its 120 ms one.
# M91/T91.43 adds the live-.lss leg (D10): fixtures/hot-window in the dev
# profile, whose app.lss is read live and polled every 250 ms -- at most 4
# loop-thread wakes a second and no frames, on a window doing nothing.
# Every phase is judged (M91/T91.52): the window's still and timer phases
# have bounds, and every timer leg a floor. Needs a display; skips with exit 77 without one (M43 §2).
set -euo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"
LAUNCH="python3 scripts/live/launch.py --script idle-count"
$LAUNCH --display-only || exit $?
# Every leg's binary is built before the first leg runs (M92/T92.96,
# R-g-close-28): a build between legs compiled whatever the tree held by
# then, so a source edit made during the run failed a later leg.
cargo build --release -q -p tasks-demo --features agent
cargo build --release -q -p daemon --features agent
cargo build -q -p hot-window --features agent
$LAUNCH --leg boundaries --exe target/release/tasks-demo \
    --expect-strategy Boundaries --expect-features "" \
    -- python3 scripts/idle_count.py {port} "${1:-60}"
$LAUNCH --leg daemon-still --exe target/release/daemon --arg=--still \
    --expect-strategy Boundaries --expect-features "" \
    -- python3 scripts/idle_count.py {port} "${1:-60}" daemon-still
$LAUNCH --leg daemon-timer --exe target/release/daemon --arg=--steady \
    --expect-strategy Boundaries --expect-features "" \
    -- python3 scripts/idle_count.py {port} "${1:-60}" daemon-timer
$LAUNCH --leg lss-still --exe target/debug/hot-window \
    --expect-strategy Boundaries --expect-features "" \
    -- python3 scripts/idle_count.py {port} "${1:-60}" lss-still
