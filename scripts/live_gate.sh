#!/usr/bin/env bash
# Open the tally window, run every live check against it, close it.
# Exit code is the verdict. Needs a display; skips with exit 77 without
# one (M43 §2).
#
# The window is launched by `scripts/live/launch.py` (M42/T42.2): the
# binary itself, not `cargo run`, on a free port (never the dev window's),
# refused if the port already answers, and checked -- socket owner and
# `app.diagnostics`' process block -- to be the pid it launched. The
# checks below run as the launcher's drive: this script again, with
# `--drive`, and FULGURITE_AGENT_ADDR pointing at that window.
#
# **The app's exit status is part of the verdict** (M42/T42.3, R18-F9).
# After the checks the launcher reads the window's log (`app log: 0
# panics`), then asks it to quit over `app.quit` and waits: anything but
# `app exit status: 0` fails the run as `app exited N`. This ended in
# `wait "$pid" || true` until then, so a panic on the way out -- the
# review's I6 -- was discarded and the gate stayed green.
set -euo pipefail
. "$(dirname "$0")/drive_window.sh"  # live windows on the monitor the user is not reading
cd "$(dirname "$0")/.."

# **One display server** (M92/T92.20): `live_gate.sh --windowing x11` and
# `--windowing wayland` build the tally with that back end and no other
# (`--no-default-features --features <it>,software`: the server, and the
# software presenter the tally draws with, M92/T92.22), prove the binary is that
# build by the libraries it links, and run the same checks.
#
# - `x11` runs on DISPLAY, with WAYLAND_DISPLAY unset.
# - `wayland` runs with DISPLAY unset, on a compositor **this script
#   starts and stops**: a headless weston on a socket of its own. Without
#   `weston` it exits 77. No other compositor is used, so the leg never
#   draws on a desktop.
if [ "${1:-}" = --windowing ]; then
    w=${2:?live-gate: --windowing x11|wayland}
    case $w in x11|wayland) ;; *) echo "live-gate: unknown windowing set '$w' (x11, wayland)" >&2; exit 2 ;; esac
    LAUNCH="python3 scripts/live/launch.py --script live-gate-$w"
    if [ "$w" = wayland ]; then
        command -v weston >/dev/null || { echo "live-gate-wayland: skip -- no \`weston\` to run a headless compositor"; exit 77; }
    else
        env -u WAYLAND_DISPLAY $LAUNCH --display-only || exit $?
        [ -n "${DISPLAY:-}" ] || { echo "live-gate-x11: skip -- no DISPLAY"; exit 77; }
    fi
    exe=$(cargo build -q -p counter-window --no-default-features --features "$w,software,agent" --message-format=json \
        | python3 -c 'import json, sys
exe = [m["executable"] for m in map(json.loads, sys.stdin) if m.get("reason") == "compiler-artifact" and m.get("executable")]
print(exe[-1])')
    mkdir -p target/live && cp "$exe" "target/live/counter-window-$w" && exe="target/live/counter-window-$w"
    # The setup, asserted: the back end asked for is linked or loadable
    # code in this binary, and the other one is absent from it.
    n_x11=$(nm -C "$exe" | grep -cE 'winit::platform_impl::(platform|linux)::x11::' || true)
    n_wl=$(nm -C "$exe" | grep -cE 'winit::platform_impl::(platform|linux)::wayland::' || true)
    echo "live-gate-$w: $exe: $n_x11 winit X11 symbols, $n_wl winit Wayland symbols"
    if [ "$w" = x11 ]; then
        [ "$n_x11" -gt 0 ] && [ "$n_wl" -eq 0 ] || { echo "live-gate-x11: FAIL -- want X11 symbols > 0 and Wayland symbols = 0" >&2; exit 1; }
        exec env -u WAYLAND_DISPLAY $LAUNCH --exe "$exe" --stop quit \
            --expect-strategy Boundaries --expect-features "" -- "$0" --drive
    fi
    [ "$n_wl" -gt 0 ] && [ "$n_x11" -eq 0 ] || { echo "live-gate-wayland: FAIL -- want Wayland symbols > 0 and X11 symbols = 0" >&2; exit 1; }
    sock="fulgurite-live-gate-$$"
    log=target/live/live-gate-wayland-weston.log
    env -u DISPLAY -u WAYLAND_DISPLAY weston --backend=headless --socket="$sock" --width=1024 --height=768 >"$log" 2>&1 &
    weston_pid=$!
    trap 'kill "$weston_pid" 2>/dev/null; wait "$weston_pid" 2>/dev/null || true' EXIT
    for _ in $(seq 50); do [ -S "${XDG_RUNTIME_DIR:-/run/user/$(id -u)}/$sock" ] && break; sleep 0.1; done
    [ -S "${XDG_RUNTIME_DIR:-/run/user/$(id -u)}/$sock" ] || { echo "live-gate-wayland: FAIL -- weston did not open $sock (see $log)" >&2; exit 1; }
    echo "live-gate-wayland: headless weston pid $weston_pid on socket $sock"
    # `presented` reads the window back, which softbuffer implements on X11
    # and not on Wayland: the agent answers "cannot read its window back".
    # Every other check runs, and in its place the canvas is compared,
    # byte for byte, with the frame this binary draws headless
    # (scripts/canvas_parity.py, M92/T92.24): it sees everything up to the
    # copy into the compositor's buffer, and not that copy.
    env -u DISPLAY WAYLAND_DISPLAY="$sock" LIVE_GATE_WITHOUT=presented LIVE_GATE_CANVAS_EXE="$exe" $LAUNCH --exe "$exe" --stop quit \
        --expect-strategy Boundaries --expect-features "" -- "$0" --drive
    exit $?
fi

if [ "${1:-}" != --drive ]; then
    LAUNCH="python3 scripts/live/launch.py --script live-gate"
    $LAUNCH --display-only || exit $?
    cargo build -q -p counter-window --features agent
    exec $LAUNCH --exe target/debug/counter-window --stop quit \
        --expect-strategy Boundaries --expect-features "" \
        -- "$0" --drive
fi

# M92/T92.24 (R-g-desk-12): on a leg that cannot read its surface back,
# the canvas against a headless render -- first, while the tally is at 0
# and nothing has pointed at it. LIVE_GATE_CANVAS_EXE is set where that
# leg launches.
if [ -n "${LIVE_GATE_CANVAS_EXE:-}" ]; then
    python3 scripts/canvas_parity.py "$LIVE_GATE_CANVAS_EXE" 0
fi
# M39/T39.1 (R14-F1): a browser's no-cors POST, byte for byte, must not
# move the tally -- and the first click below must (the accept half).
python3 scripts/browser_replay.py "$FULGURITE_AGENT_ADDR" \
    crates/fulgurite-agent/tests/browser/firefox156-fetch-no-cors.bin '#value' \
    --pid "$FULGURITE_LIVE_PID"
before=$(python3 scripts/agent_client.py call ui.resolve '{"selector":"#value"}' | python3 -c 'import json,sys; print(json.load(sys.stdin)["value"])')
python3 scripts/agent_client.py click '#inc' >/dev/null
after=$(python3 scripts/agent_client.py call ui.resolve '{"selector":"#value"}' | python3 -c 'import json,sys; print(json.load(sys.stdin)["value"])')
echo "live-gate: an ordinary click moves the tally: #value $before -> $after"
[ "$before" != "$after" ] || { echo "live-gate: the accept click did not land" >&2; exit 1; }
# Warm the clocks: the first frames after launch run ~4x slower.
for _ in $(seq 20); do python3 scripts/agent_client.py click '#inc' >/dev/null; done
# The tally publishes five Buttons (#inc, #dec, #inc10, #dec10, #reset). Fewer means
# the Button checks below judge fewer controls -- none, for a build whose
# widgets publish no role (M30) -- and pass (M91/T91.52). A read-back
# that cannot be made exits 77, which `just live` counts as a skip.
# LIVE_GATE_WITHOUT names a check a leg cannot make (the Wayland leg's
# `presented`, set where that leg launches, with the reason).
# shellcheck disable=SC2086
python3 scripts/ui_check.py all --min-buttons 5 ${LIVE_GATE_WITHOUT:+--without $LIVE_GATE_WITHOUT}
