#!/usr/bin/env bash
# A program's own renderer, in a window -- M92/T92.46 (R-g-trait-12,
# docs/plan-goal-fixes-d06e7bec.md).
#
# fixtures/renderer-seam's window is drawn by `Flat`, a renderer written
# against the core's `Renderer` and the shell's `Raster` and nothing else
# of the framework's renderers, handed to the window with
# `Program::renderer_with`. scripts/renderer_seam.py is the drive: which
# backend the window says it has, the window's frame against the same
# renderer's headless one, and a click's partial redraw against a full
# repaint. Needs a display; exits 77 without one (scripts/live/launch.py).
#
#   scripts/renderer_seam.sh             the gate
#   scripts/renderer_seam.sh --selftest  the drive's refusals, on canned replies
set -euo pipefail
. "$(dirname "$0")/drive_window.sh"  # live windows on the monitor the user is not reading
cd "$(dirname "$0")/.."

if [ "${1:-}" = --selftest ]; then
    exec python3 scripts/renderer_seam.py --selftest
fi
if [ "${1:-}" != --drive ]; then
    LAUNCH="python3 scripts/live/launch.py --script renderer-seam"
    $LAUNCH --display-only || exit $?
    cargo build -q -p renderer-seam
    # The count the window opens at, so the first frame is not a default.
    exec env RENDERER_SEAM_EXE=target/debug/renderer-seam $LAUNCH --exe target/debug/renderer-seam --arg 3 --stop quit \
        --expect-strategy Boundaries --expect-features "" \
        -- "$0" --drive
fi
python3 scripts/renderer_seam.py "$RENDERER_SEAM_EXE" 3
