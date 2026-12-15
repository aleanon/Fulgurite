#!/usr/bin/env bash
# T15.12: the *live* half of the backend comparison.
#
# `cargo test -p fulgurite-wgpu` compares the two renderers headlessly,
# which is the gate. This compares them through the whole stack -- window,
# swapchain, present, compositor -- by running ONE binary twice, once on each
# backend, and reading the window back off the X server both times.
#
# It exists because "rendered" and "shown" are different claims, and this
# project has been caught by the gap between them before: the first partial
# redraw skipped the present entirely and left another window's pixels on
# screen (crates/fulgurite-winit/src/surface.rs). A headless test cannot
# see that. Measured 2026-09-07: worst channel delta 1, docs/results-gpu.md.
#
# Needs a display, an adapter, and `xwd`, and skips with exit 77 when any
# of the three is missing (M43 §2.2). A machine with no adapter is the
# configuration the CPU fallback exists for, but this gate claims a
# comparison happened, and until M43/T43.13 it exited 0 without making
# one; `just live` refuses a 77 unless FULGURITE_ALLOW_SKIP=1.
#
# Each window is launched by `scripts/live/launch.py` (M42/T42.2) with
# `--no-agent`: the grab runs while the launcher checks the window is
# still alive, and the log is per worktree (`target/live/gpu-parity-*.log`).
set -euo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"

# ---- leg checks (M91/T91.59, R-scripts-gates-4) -------------------------
# Every leg names the backend it ran on, from the window's own log line
# (`fulgurite: gpu (...)` or `fulgurite: software (softbuffer)`). A
# software leg whose FULGURITE_BACKEND was ignored ran on the GPU, and a
# comparison of the GPU with itself agrees. `selftest_leg_checks` below
# runs these functions on synthetic logs, both directions.
LIVE_LOGS=${LIVE_LOGS:-target/live}
# require_backend LEG gpu|software
require_backend() {
    local log="$LIVE_LOGS/gpu-parity-$1.log" line
    line=$(grep -m1 -E '^fulgurite: (gpu \(|software \()' "$log" 2>/dev/null || true)
    echo "gpu-parity: leg $1 ran on: ${line#fulgurite: } (expected $2)"
    case "$2:$line" in
        "gpu:fulgurite: gpu ("*|"software:fulgurite: software (softbuffer)") ;;
        *) echo "gpu-parity: leg $1 did not run on the $2 backend (${line:-no backend line in $log})" >&2; return 1 ;;
    esac
}
# drops_in_bounds TRIED: the window attempted at least the first frame and
# its 3 retries (a lower bound, or a switch that dropped nothing passes),
# and stopped by 8.
drops_in_bounds() {
    echo "gpu-parity: 20 drops armed: the window attempted $1 presents in 3 s idle (bounds 4..8: 1 + 3 retries + exposes)"
    if [ "$1" -lt 4 ]; then
        echo "gpu-parity: only $1 dropped presents logged -- the drop switch did not fire, so nothing was tested" >&2
        return 1
    fi
    if [ "$1" -gt 8 ]; then
        echo "gpu-parity: a surface that never came back kept the window retrying ($1 presents)" >&2
        return 1
    fi
}
# Both directions on synthetic logs: what each check accepts, and what it
# refuses by name. `./scripts/gpu_parity.sh --selftest` (in `just static`;
# no display, no build).
selftest_leg_checks() {
    local d fail=0
    # The window comparison's own two directions (M91/T91.63).
    python3 scripts/live/gpu_compare.py --selftest || fail=1
    d=$(mktemp -d)
    LIVE_LOGS=$d
    printf 'fulgurite: gpu (llvmpipe (LLVM 19, 256 bits)), shared context (1 surface), surface Bgra8UnormSrgb\n' > "$d/gpu-parity-a.log"
    printf 'fulgurite: software (softbuffer)\n' > "$d/gpu-parity-b.log"
    : > "$d/gpu-parity-c.log"
    expect() { # WANT(ok|refused) CMD...
        local want=$1; shift
        if "$@" >/dev/null 2>"$d/err"; then got=ok; else got=refused; fi
        echo "gpu-parity selftest: $* -> $got (want $want)${got:+ }$(head -c 120 "$d/err")"
        [ "$got" = "$want" ] || fail=1
    }
    expect ok      require_backend a gpu
    expect ok      require_backend b software
    expect refused require_backend a software   # a software leg that ran on the GPU
    expect refused require_backend b gpu
    expect refused require_backend c software   # no backend line at all
    expect refused drops_in_bounds 0            # the drop switch dropped nothing
    expect refused drops_in_bounds 3
    expect ok      drops_in_bounds 4
    expect ok      drops_in_bounds 8
    expect refused drops_in_bounds 9
    rm -rf "$d"
    [ "$fail" -eq 0 ] && echo "gpu-parity selftest: ok" || { echo "gpu-parity selftest: FAIL" >&2; return 1; }
}
if [ "${1:-}" = --selftest ]; then
    selftest_leg_checks
    exit $?
fi
# ---- end leg checks ------------------------------------------------------

. scripts/drive_window.sh  # live windows on the monitor the user is not reading
LAUNCH="python3 scripts/live/launch.py --script gpu-parity"
$LAUNCH --display-only || exit $?
if ! command -v xwd >/dev/null; then
    echo "gpu-parity: no xwd -- skipped (77)"
    exit 77
fi

# `fulgurite-winit/test-hooks` on the three builds without an agent
# (M92/T92.25): the launcher places every window through the hooks, and a
# build without them refuses to start with one set.
cargo build --release -p minimal --features gpu,fulgurite-winit/test-hooks
# Every leg's binary first (M102/T102.13, R-g-close-52): a build between
# legs compiled whatever the tree held by then. Four outputs, none shared.
cargo build --release -p showcase --features gpu,fulgurite-winit/test-hooks
cargo build -q -p minimal --features gpu,fulgurite-winit/test-hooks
cargo build -q -p showcase --features gpu,agent
bin=target/release/minimal
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT

# grab LEG OUT [K=V]: the window on one backend, read back off the X server.
grab() {
    $LAUNCH --no-agent --settle 3 --leg "$1" --exe "$bin" ${3:+--env "$3"} \
        -- bash -c "xwd -name minimal -out '$2' 2>/dev/null || true"
}

grab gpu "$tmp/gpu.xwd"
if ! grep -q '^fulgurite: gpu' target/live/gpu-parity-gpu.log; then
    # A skip only when the window said it had no adapter (T95.15).
    rc=0; why=$(scripts/gpu_skip.sh target/live/gpu-parity-gpu.log 1) || rc=$?
    echo "gpu-parity: $why"
    exit $rc
fi
grab software "$tmp/cpu.xwd" "FULGURITE_BACKEND=software"
require_backend gpu gpu
require_backend software software

# By row and by column against the leg's measured baseline, not 1% of the
# window (M91/T91.63, R-wgpu-4): `scripts/live/gpu_compare.py`.
# A failed comparison is reported at the end, so every leg's numbers print.
compare_failed=0
python3 scripts/live/gpu_compare.py minimal "$tmp/gpu.xwd" "$tmp/cpu.xwd" || compare_failed=1

# ---- M82/T82.6: paths, through the whole stack -------------------------
# The showcase opened on its PaintBox entry (a filled star and a stroked
# arc, `examples/showcase/src/catalog.rs`) on each backend, read back off the
# X server and compared as above. The GPU draws a path as R8 masks in the
# glyph atlas, rasterised by the software canvas's own `rasterize_path`, so
# the headless gate (`tests/parity.rs`, `paths_agree_across_backends`) holds
# them to one blend's rounding; this leg holds the presented window to its
# own measured baseline, by row and by column (M91/T91.63; until then 1% of
# the window, 8,512 px, more than all of PaintBox's ink). The GPU
# window logs K82d's number once -- path-mask texels as a share of the path
# atlas's starting size (bound 25%; the glyph atlas's until M92/T92.82 gave
# paths their own) -- and the leg requires the line: a
# window that drew no path mask has no number to give.
# M82/T82.8: and the VectorText entry (one run at 0, 30 and 90 degrees, its
# outlines one path each), whose first frame is K82d's second reading.
for name in PaintBox VectorText; do
# The index in the binary's own catalogue (`showcase --entries`), not in
# `catalog.rs`'s text, which counts entries behind a feature this build may
# lack (M83/T83.6's `ShaderView`).
entry=$(target/release/showcase --entries | awk -F'\t' -v n="$name" '$1 == n && !f {print NR - 1; f = 1}')
[ -n "$entry" ] || { echo "gpu-parity: no $name entry in the showcase's --entries" >&2; exit 1; }
leg=$(echo "$name" | tr '[:upper:]' '[:lower:]')
sgrab() {
    $LAUNCH --no-agent --settle 3 --leg "$1" --exe target/release/showcase --arg "$entry" ${3:+--env "$3"} \
        -- bash -c "xwd -name showcase -out '$2' 2>/dev/null || true"
}
sgrab "$leg-gpu" "$tmp/pb-gpu.xwd"
sgrab "$leg-software" "$tmp/pb-cpu.xwd" "FULGURITE_BACKEND=software"
require_backend "$leg-gpu" gpu
require_backend "$leg-software" software
k82d=$(grep -m1 '^fulgurite: path masks' "target/live/gpu-parity-$leg-gpu.log" || true)
if [ -z "$k82d" ]; then
    echo "gpu-parity: the $name window (entry $entry) logged no path-mask line -- the GPU drew no path" >&2
    exit 1
fi
echo "gpu-parity: $name (entry $entry): ${k82d#fulgurite: }"
python3 scripts/live/gpu_compare.py "$leg" "$tmp/pb-gpu.xwd" "$tmp/pb-cpu.xwd" || compare_failed=1
share=$(echo "$k82d" | sed -nE 's/.* ([0-9.]+)% of the path atlas.*/\1/p')
if [ -z "$share" ] || awk -v s="$share" 'BEGIN { exit !(s + 0 > 25) }'; then
    echo "gpu-parity: K82d fires or is unreadable: path masks take ${share:-?}% of the path atlas's start (bound 25%)" >&2
    exit 1
fi
done

# ---- M47/T47.0 (R7-F7): a dropped present on an IDLE window ------------
# `Gpu::present` swallowed Outdated/Lost and returned nothing, and the
# window asks for another frame only while something animates, so an idle
# window whose present was dropped stayed unpainted until input arrived.
# A DEBUG build with FULGURITE_GPU_DROP_FIRST=n drops the first n presents;
# the window is left alone for 3 s and read back once, then compared with
# the GPU capture above. Not "more than one distinct value", which the
# plan named: a window that never presented reads back whatever the X
# server has under it -- 2578 distinct values with every present dropped
# -- so only a comparison with the real frame can tell. n=0 is the
# accepting leg: the same debug build with nothing dropped must match.
# FULGURITE_GPU_DROP_MORE=k adds a leg (it fails the comparison when k passes
# the retry bound, which is what the last step below is for).
for n in 0 2 ${FULGURITE_GPU_DROP_MORE:-}; do
    echo "== dropped the first $n presents, idle =="
    $LAUNCH --no-agent --settle 3 --leg "drop$n" --exe target/debug/minimal \
        --env FULGURITE_GPU_DROP_FIRST=$n \
        -- bash -c "xwd -name minimal -out '$tmp/drop.xwd' 2>/dev/null || true"
    require_backend "drop$n" gpu
    python3 - "$tmp/drop.xwd" "$tmp/gpu.xwd" "$n" <<'PY'
import struct, sys

def load(path):
    d = open(path, 'rb').read()
    h = struct.unpack('>25I', d[:100])
    hdr, w, ht, bpp, bpl, ncolors = h[0], h[4], h[5], h[11], h[12], h[19]
    px, step = d[hdr + ncolors * 12:], bpp // 8
    return w, ht, [bytes(px[y * bpl + x * step:y * bpl + x * step + 3]) for y in range(ht) for x in range(w)]

w, h, a = load(sys.argv[1])
_, _, b = load(sys.argv[2])
if len(a) != len(b):
    sys.exit("gpu-parity: the dropped-present window is a different size")
over = sum(1 for pa, pb in zip(a, b) if max(abs(x - y) for x, y in zip(pa, pb)) > 8)
print(f"gpu-parity: dropped the first {sys.argv[3]} presents, idle 3 s: {over} px "
      f"({over / len(a) * 100:.3f}%) differ from the presented frame (bound 1%)")
if over / len(a) > 0.01:
    sys.exit(f"gpu-parity: after {sys.argv[3]} dropped presents the idle window is not the "
             f"frame -- nothing asked for another one (R7-F7)")
PY
done

# ---- M47/T47.4: a surface that never comes back must not spin ---------
# Past MAX_PRESENT_RETRIES (3) dropped presents in a row the window stops
# asking. With twenty drops armed, count the presents it attempted in 3 s
# of idle (the switch logs one line per drop): the first frame, three
# retries, and whatever the window manager's own exposes ask for -- well
# under twenty. A window that retried without a bound would burn through
# all twenty and then present, which is why the count and not the
# picture is the check here.
echo "== dropped the first 20 presents: the window stops asking =="
$LAUNCH --no-agent --settle 3 --leg drop20 --exe target/debug/minimal \
    --env FULGURITE_GPU_DROP_FIRST=20 -- true
require_backend drop20 gpu
tried=$(grep -c "FULGURITE_GPU_DROP_FIRST: present dropped" "$LIVE_LOGS/gpu-parity-drop20.log" || true)
drops_in_bounds "$tried"

# ---- M51/T51.1 (R9-F1): an atlas give-up reaches app.perf --------------
# The glyph atlas grows to the device's limit, so no real screen gives up
# any more; a DEBUG build with FULGURITE_GPU_ATLAS_MAX=64 caps it at 64², which
# the showcase's first frame overflows. The renderer logs its first
# give-up once; app.perf must report a non-zero running count beside it.
# The accepting leg, uncapped, must report 0 -- a number, not null, which
# is what says the frame came from a renderer with an atlas at all.
for cap in 64 none; do
    echo "== glyph atlas cap: $cap =="
    envs=(); [ "$cap" = none ] || envs=(--env "FULGURITE_GPU_ATLAS_MAX=$cap")
    $LAUNCH --leg "atlas-$cap" --exe target/debug/showcase "${envs[@]}" \
        -- bash -c 'sleep 1; python3 scripts/agent_client.py call app.perf > "$1"' _ "$tmp/perf-$cap.json"
    require_backend "atlas-$cap" gpu
    python3 - "$tmp/perf-$cap.json" "target/live/gpu-parity-atlas-$cap.log" "$cap" <<'PY'
import json, sys
perf = json.load(open(sys.argv[1]))
perf = perf.get("result", perf)
log = open(sys.argv[2], errors="replace").read()
logged = log.count("did not fit the glyph atlas")
n = perf.get("atlas_give_ups")
print(f"gpu-parity: atlas cap {sys.argv[3]}: app.perf atlas_give_ups = {n}; the renderer logged "
      f"{logged} give-up line(s) (it logs the first only)")
if n is None:
    sys.exit("gpu-parity: app.perf carried no atlas count -- the frames did not come from the GPU backend")
if sys.argv[3] == "none":
    if n != 0 or logged:
        sys.exit(f"gpu-parity: an uncapped atlas gave up ({n}, {logged} logged)")
elif n < 1 or logged != 1:
    sys.exit(f"gpu-parity: a 64² atlas gave up but app.perf reports {n} and the log {logged}")
PY
done

if [ "$compare_failed" -ne 0 ]; then
    echo "gpu-parity: FAIL -- the backends disagree beyond a leg's baseline (the gpu_compare lines above)" >&2
    exit 1
fi
