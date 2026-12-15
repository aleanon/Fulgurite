#!/usr/bin/env bash
# M95/T95.23 and T95.24's arm (`docs/results-costs-m95d.md`): X roundtrips
# per frame and presents per resize, counted on the window's own X
# connection -- `just resize-cost`.
#
# On the display already set (`DISPLAY`; the reference is the private
# Xephyr `:73`, which has no window manager, so a configure is applied as
# asked). A pass-through proxy on the next free display number counts the
# window's requests by opcode (scripts/resize_cost.py, `proxy`), and the
# window alone is launched on it; the drive talks to the real display.
# `examples/two-windows`, release, the software canvas, with its agent,
# through scripts/live/launch.py. Prints
#
#   GetGeometry per frame N (bound 0.05)
#   presents per resize N (bound 1.00 + lone Exposes L/20 = B)
#
# per leg: scale 1 and scale 2 through the proxy, and a third leg direct on
# the display (presents only, printed and not judged), since the proxy's
# hop changes how the server's events are split across the window's reads.
# A lone Expose is one the server sent the window in a read with no
# ConfigureNotify for it: the platform's own redraw, allowed one present
# each (the owner's Q12, docs/plan-review-fixes-7536906f.md §4). Only the
# proxy sees the stream, so the direct leg cannot count them.
#
# and fails past either bound, or when a resize was never presented at its
# new size. A measurement, not in `just ci`: it opens a window. Skips (77)
# with no display, or without python3-xlib.
set -euo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"
LAUNCH="python3 scripts/live/launch.py --script resize-cost"
$LAUNCH --display-only || exit $?
python3 -c 'import Xlib.ext.xtest' 2>/dev/null || { echo "resize-cost: python3-xlib (XTest) is not installed"; exit 77; }
unset WAYLAND_DISPLAY
real=${DISPLAY#:}
real=${real%%.*}
[ -e "/tmp/.X11-unix/X$real" ] || { echo "resize-cost: DISPLAY=$DISPLAY has no local socket to proxy"; exit 1; }
for n in $(seq 74 99); do [ -e /tmp/.X11-unix/X$n ] || break; done
mkdir -p target/live
ctrl="$PWD/target/live/resize-cost.ctrl"
python3 scripts/resize_cost.py proxy "$n" "$real" "$ctrl" >target/live/resize-cost-proxy.log 2>&1 &
proxy=$!
trap 'kill $proxy 2>/dev/null || true' EXIT
for _ in $(seq 100); do [ -S "$ctrl" ] && break; sleep 0.05; done
[ -S "$ctrl" ] || { echo "resize-cost: the proxy did not start"; cat target/live/resize-cost-proxy.log; exit 1; }
# The window's own placement means nothing on a private display.
export FULGURITE_WINDOW_POS=
# Every leg's binary first (M102/T102.13, R-g-close-52): a build between
# legs compiled whatever the tree held by then.
cargo build --release -q -p two-windows --features agent
cargo build --release -q -p panic-app --features agent,reload
# Two legs: scale 1, and scale 2 forced with the window's own
# FULGURITE_SCALE (M57/D6's leg forces it the same way, since winit
# ignores WINIT_X11_SCALE_FACTOR under Xephyr), so a size kept from
# `Resized` is checked where logical and physical sizes differ.
status=0
for scale in 1 2; do
    FULGURITE_REAL_DISPLAY="$DISPLAY" $LAUNCH --leg "scale$scale" --exe target/release/two-windows \
        --env "DISPLAY=:$n" --env FULGURITE_BACKEND=software --env "FULGURITE_SCALE=$scale" \
        --expect-strategy Boundaries --expect-features shaping --stop quit \
        -- python3 scripts/resize_cost.py drive {port} "$ctrl" "$scale" || status=1
done
# And the presents per resize with no proxy between the window and the
# display: the extra hop changes how the server's events are split across
# the window's reads, and so whether a resize's Expose folds into its frame
# (docs/results-costs-m95d.md, T95.23). Requests and lone Exposes are not
# counted here, so its presents per resize are printed, not judged.
FULGURITE_REAL_DISPLAY="$DISPLAY" $LAUNCH --leg direct --exe target/release/two-windows \
    --env FULGURITE_BACKEND=software --env FULGURITE_SCALE=1 \
    --expect-strategy Boundaries --expect-features shaping --stop quit \
    -- python3 scripts/resize_cost.py drive {port} - 1 || status=1
# R-i-close-17: a resize under M36's panic screen keeps the new size, on
# the screen and after a retry (examples' panic fixture, `reload` so a
# release build recovers).
$LAUNCH --leg panic --exe target/release/panic-app --arg=--window \
    --env FULGURITE_BACKEND=software \
    --expect-strategy Boundaries --expect-features reload --expect-panics 1 --stop quit \
    -- python3 scripts/resize_cost.py panic {port} || status=1
exit "$status"
