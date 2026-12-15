#!/usr/bin/env bash
# M36/T36.3 (docs/plan-panic-recovery.md): a panic in a live window shows
# where it happened and the window survives it — under both invalidation
# strategies, built --release WITH `reload` (rule 3). Then the build that
# must not recover: --release WITHOUT `reload` must still die, so the cfg
# is known to switch both ways. Needs a display; skips with exit 77
# without one (M43 §2).
#
# **Each leg names the process it drove** (M42/T42.2): through
# `scripts/live/launch.py`, which refuses a port that already answers and
# checks the socket's owner and the process's own `app.diagnostics` --
# strategy, and `reload` present exactly where the leg says it is. The
# last leg is expected to die, and the launcher asserts that it did.
set -euo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"
. scripts/drive_window.sh  # live windows on the monitor the user is not reading
LAUNCH="python3 scripts/live/launch.py --script panic-drive"
$LAUNCH --display-only || exit $?
# M97/T97.8's leg moves the real pointer through XTEST (python-xlib): a
# prerequisite, so its absence is a skip and never a silent pass.
python3 -c "import Xlib.ext.xtest" 2>/dev/null || { echo "panic-drive: python-xlib (XTEST) is missing -- skipped (77)"; exit 77; }
# Every leg's binary first (M102/T102.13, R-g-close-52): a build between
# legs compiled whatever the tree held by then.
LEG_SCRIPT=panic-drive . scripts/live/leg_bins.sh
leg_bin everything target/release/panic-app -- --release -q -p panic-app --features agent,reload,everything
leg_bin boundaries target/release/panic-app -- --release -q -p panic-app --features agent,reload
leg_bin norecover target/release/panic-app -- --release -q -p panic-app --features agent
for strategy in everything boundaries; do
    echo "== $strategy =="
    expect=(--expect-strategy Boundaries --expect-features reload)
    if [ "$strategy" = everything ]; then
        expect=(--expect-strategy Everything --expect-features reload)
    fi
    # Fourteen panics, all provoked: the thirteen sites (site 8 since M80/T80.5,
    # site 9 -- App::wake_in_ms -- since M84/T84.3, site 10 -- App::images
    # -- since M84/T84.6, site 11 -- App::answered -- since M88/T88.3, site
    # 12 -- a tray's enabled fn -- since M90/T90.6, site 13 -- a widget's
    # cursor_at -- since M98/T98.4), and site 1 again for the timer step.
    # Exact, so a fifteenth is a failure (M42/T42.3).
    $LAUNCH --leg "$strategy" --exe "$LEG_BINS/$strategy" --arg=--window "${expect[@]}" --expect-panics 14 \
        -- python3 scripts/panic_drive.py {port} "$strategy"
    # M97/T97.8 (R-k-platform-1): a pointer moved under the screen is where
    # the click after R lands. One panic, provoked by a real click; and
    # M98/T98.4's second, site 13 by the real pointer, its screen read from
    # the window's own pixels.
    $LAUNCH --leg "$strategy-cursor" --exe "$LEG_BINS/$strategy" --arg=--window "${expect[@]}" --expect-panics 2 \
        -- python3 scripts/panic_cursor.py {port} "$strategy"
done

echo "== release without reload: must still die =="
$LAUNCH --leg norecover --exe "$LEG_BINS/norecover" --arg=--window \
    --expect-strategy Boundaries --expect-features "" --expect-exit nonzero \
    -- python3 - {port} <<'PY'
import json, socket, sys
s = socket.create_connection(("127.0.0.1", int(sys.argv[1])), timeout=5)
f = s.makefile("rwb")
def call(i, m, p):
    f.write((json.dumps({"jsonrpc": "2.0", "id": i, "method": m, "params": p}) + "\n").encode()); f.flush()
    return f.readline()
r = json.loads(call(1, "app.failure", {}))["result"]
assert r.get("supported") is False, f"a release build without reload claims recovery: {r!r}"
call(2, "input.click", {"selector": "#arm1"})
try:
    call(3, "input.click", {"selector": "#go"})
except Exception:
    pass
PY
echo "panic-drive: release without reload died, as it must"
