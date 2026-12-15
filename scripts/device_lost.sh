#!/usr/bin/env bash
# M92/T92.80 (R-g-gpu-2): a GPU device lost under a running window moves
# every window on it to the software canvas.
#
# A debug window started with FULGURITE_GPU_LOSE_AFTER=n destroys its
# device after n presents of any surface on it, which is what a driver
# reset looks like to wgpu (the lost callback fires and every object on
# the device becomes invalid). Two legs:
#
# - `two-windows`: examples/two-windows on the GPU, both windows open on
#   one shared context, the device destroyed after both have presented
#   (scripts/device_lost.py drives the count). After the loss each
#   window's next frame is read back with `xwd -id` and must be drawn,
#   with its own program's image at its `#swatch`, and `app.presents`
#   names the software backend for both, the idle detail window included.
# - `no-software`: a debug showcase built without the `software` feature,
#   the same switch: `run` answers `RunError::DeviceLost`, the process
#   exits 1, and the line on stderr says why.
#
# Before T92.80 the loss went unseen: wgpu's default uncaptured-error
# handler panicked at the first readback, and a window presented a dead
# target forever (tests/device_lost.rs in fulgurite-wgpu holds the
# headless half). Each leg names the process it drove (M42/T42.2).
#
# Needs a display; skips with exit 77 without one (M43 §2). An adapter is
# required: a machine with none exits 77 from the first leg's setup.
set -euo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"
LAUNCH="python3 scripts/live/launch.py --script device-lost"
$LAUNCH --display-only || exit $?

# Every leg's binary first (M102/T102.13, R-g-close-52): a build between
# legs compiled whatever the tree held by then.
cargo build -q -p two-windows --features gpu,agent
cargo build -q -p showcase --no-default-features --features agent,gpu
mkdir -p target/live
cp target/debug/showcase target/live/showcase-gpu-only-debug

echo "== two-windows =="
(
    . scripts/drive_window.sh
    $LAUNCH --leg two-windows --exe target/debug/two-windows \
        --env FULGURITE_BACKEND=gpu --env FULGURITE_GPU_LOSE_AFTER=40 \
        --expect-strategy Boundaries --expect-features shaping \
        -- python3 scripts/device_lost.py {port} {pid} {log}
)

echo "== no-software =="
# The Spinner entry, by name, from the binary (as the drives do, M83b): it
# animates, so the window presents on its own and the switch's count runs.
entry=$(target/live/showcase-gpu-only-debug --entries | awk -F'\t' '$1 == "Spinner" { print NR - 1; exit }')
[ -n "$entry" ] || { echo "device-lost: the showcase has no Spinner entry"; exit 1; }
# The showcase serves its default address when none is given; a free port,
# so a window already on that one cannot turn this exit into a 3.
free=$(python3 -c 'import socket; s = socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])')
$LAUNCH --leg no-software --exe target/live/showcase-gpu-only-debug --arg "$entry" --no-agent \
    --env FULGURITE_BACKEND=gpu --env FULGURITE_GPU_LOSE_AFTER=2 \
    --env "FULGURITE_AGENT_ADDR=127.0.0.1:$free" \
    --stop wait --timeout 60 --expect-exit 1
log=target/live/device-lost-no-software.log
# A skip only when scripts/gpu_skip.sh calls it one (M96, R-j-close-1): a
# pipeline or surface the window could not make is a failure, though the
# same no-adapter line follows it. Its FAIL verdict here only means "not a
# skip"; the checks below judge the leg.
v=0; why=$(scripts/gpu_skip.sh "$log" 1) || v=$?
if [ "$v" = 77 ]; then
    echo "device-lost [no-software]: NOT MEASURED -- $why"
    exit 77
fi
destroyed=$(grep -c 'FULGURITE_GPU_LOSE_AFTER: destroying the device' "$log" || true)
line=$(grep -m1 'the GPU device under the window was lost' "$log" || true)
echo "device-lost [no-software]: devices destroyed $destroyed (want 1); the line that says why: '${line:-absent}'"
[ "$destroyed" -eq 1 ] || { echo "device-lost: FAIL -- the switch did not fire in the GPU-only build"; exit 1; }
grep -q 'built without the `software` feature' <<<"$line" \
    || { echo "device-lost: FAIL -- a GPU-only build that lost its device must say it has no \`software\` feature to move to"; exit 1; }

echo "device-lost: both windows moved to the software canvas, and the GPU-only build returned the loss"
