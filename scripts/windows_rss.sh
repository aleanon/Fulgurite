#!/usr/bin/env bash
# M89b/T89.9: what each window costs resident -- `just windows-rss`.
#
# `examples/two-windows`, release, `VmRSS` 4 s after the process started
# with one window and 4 s after its second window opened, median of three
# launches (`docs/results-gpu.md` §5's method), on the GPU and on the
# software canvas. Prints the medians and each window's delta:
#
# - the first GPU window over the software one: what opening a context
#   costs (§5's 174 MB, re-read here on this example);
# - the second window over the first, on each backend: what one more
#   window costs. Since T89.10 the GPU windows share one context, and
#   K89b (`docs/plan-windows.md`) compares this delta with T89.9's
#   separate-context arm, printed both ways: the raw `VmRSS` delta (K89b
#   as first written) and the GPU share (GPU delta less the software
#   delta of the same launches), which is the quantity the owner judged
#   K89b on, 2026-10-07 (`docs/results-windows.md` T89.10).
#
# The GPU legs need a real adapter, so this runs on the user's display,
# off the monitor they read and without focus (scripts/drive_window.sh);
# a display with no adapter (Xephyr) falls back to the software canvas,
# which the setup check refuses. Each launch goes through
# scripts/live/launch.py and quits over `app.quit`. Skips (77) with no
# display.
#
# WHAT FAILS IT (M91, R-l-34). Until then nothing did: K89b printed FIRES
# and the script exited 0, so `just live` reported `windows-rss: pass`
# with the sharing it measures undone. It fails now on what the owner's
# ruling bounds -- the second GPU window's **GPU share**, under 50% of
# T89.9's 17.5 MB -- and not on the raw ratio, which is printed as "not
# judged" and reads about 82% on the shipped build by construction. It
# also fails when a leg has other than three launches, or (in
# windows_rss.py) when window 2 never presented. `--selftest` judges
# canned launches both ways and drives windows_rss.py against a stub
# agent; it is in `just static` and needs no display and no build.
set -euo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"

# judge FILE -- the medians, the deltas and K89b, from a file of
# `rss: <leg> <kB one> <kB two>` lines. Exit 1 when K89b fires on the GPU
# share, or a leg is short of three launches.
judge() {
    python3 - "$1" <<'PY'
import statistics, sys
rows = {}
for line in open(sys.argv[1]):
    if line.startswith("rss: "):
        _, leg, one, two = line.split()
        rows.setdefault(leg, []).append((int(one), int(two)))
med = {leg: (statistics.median(o for o, _ in v), statistics.median(t for _, t in v),
             statistics.median(t - o for o, t in v)) for leg, v in rows.items()}
for leg, v in rows.items():
    print(f"  ..  {leg}: one window {[o for o, _ in v]} kB, two {[t for _, t in v]} kB")
for leg in ("gpu", "software"):
    got = len(rows.get(leg, []))
    if got != 3:
        sys.exit(f"windows-rss: FAIL -- setup: {got} `rss: {leg}` launches (want 3), so there is no median of three")
g, sw = med["gpu"], med["software"]
mb = lambda kb: kb / 1024
print(f"windows-rss: median of 3 -- software {mb(sw[0]):.1f} -> {mb(sw[1]):.1f} MB, "
      f"gpu {mb(g[0]):.1f} -> {mb(g[1]):.1f} MB")
print(f"windows-rss: first GPU window over software {mb(g[0] - sw[0]):.1f} MB; "
      f"second window: gpu +{mb(g[2]):.1f} MB, software +{mb(sw[2]):.1f} MB")
# The second window's delta holds what its own program costs on either
# backend, so the GPU's share of it is the difference of the two medians.
# Since M102/T102.14 the second window is the list again
# (TWO_WINDOWS_SAME), not the detail, whose Arabic label loaded fallback
# faces the list never needs.
share = g[2] - sw[2]
print(f"windows-rss: the second window's GPU share (gpu delta - software delta) {mb(share):.1f} MB")
# K89b: against T89.9's separate-context arm (docs/results-windows.md
# T89.9, median of three: GPU +91.9 MB, of which +17.5 MB the GPU's share).
# Judged on the GPU share (owner, 2026-10-07); the raw ratio is printed
# beside it, and cannot fall below 74.5 / 91.9 = 81% (the fonts both
# backends pay).
SEP_RAW, SEP_SHARE = 91.9, 17.5
raw_ratio, share_ratio = mb(g[2]) / SEP_RAW, mb(share) / SEP_SHARE
print(f"windows-rss: K89b raw {mb(g[2]):.1f} / {SEP_RAW} MB = {raw_ratio:.0%} (bound < 50%, not judged); "
      f"GPU share {mb(share):.1f} / {SEP_SHARE} MB = {share_ratio:.0%} (bound < 50%: "
      f"{'holds' if share_ratio < 0.5 else 'FIRES'})")
if share_ratio >= 0.5:
    sys.exit(f"windows-rss: FAIL -- K89b fires: the second GPU window's GPU share is {mb(share):.1f} MB, "
             f"{share_ratio:.0%} of the separate-context {SEP_SHARE} MB (bound < 50%)")
PY
}

# Both directions, on canned input: the judge on the launches
# docs/results-windows.md records (T89.10's shared context, which holds,
# and T89.9's context per window, which fires), and windows_rss.py against
# a stub agent whose second window does and does not present.
selftest() {
    local d fail=0 got
    d=$(mktemp -d)
    expect() { # WANT(ok|refused) NAME-REGEX CMD...
        local want=$1 name=$2; shift 2
        if "$@" >"$d/out" 2>&1; then got=ok; else got=refused; fi
        echo "windows-rss selftest: $* -> $got (want $want): $(grep -m1 -E "$name" "$d/out" || echo "NO LINE MATCHING /$name/")"
        [ "$got" = "$want" ] && grep -qE "$name" "$d/out" || fail=1
    }
    # T89.10, shared: GPU share 1.0 MB of 17.5 = 6%. Raw 82%, not judged.
    printf 'rss: gpu %s\n' '199744 276944' '199724 276984' '199604 276796' > "$d/shared"
    printf 'rss: software %s\n' '30456 106640' '30400 106636' '30384 106596' >> "$d/shared"
    # T89.9, a context per window: GPU share 17.5 MB = 100%.
    printf 'rss: gpu %s\n' '236268 328600' '202500 296624' '202352 297316' > "$d/separate"
    printf 'rss: software %s\n' '30180 106468' '30304 106492' '30264 106516' >> "$d/separate"
    head -n 5 "$d/shared" > "$d/short"
    expect ok      'GPU share .* = 6% \(bound < 50%: holds\)' judge "$d/shared"
    expect refused 'FAIL -- K89b fires: .* 17\.[0-9] MB, 10[0-9]% of' judge "$d/separate"
    expect refused 'setup: 2 `rss: software` launches \(want 3\)' judge "$d/short"
    # The stub answers one request a line, as the agent does.
    stub() { # PRESENTS -> prints the port it listens on, serves one client
        python3 - "$1" "$d/port" <<'PY' &
import json, socket, sys
presents, portfile = int(sys.argv[1]), sys.argv[2]
srv = socket.socket(); srv.bind(("127.0.0.1", 0)); srv.listen(1)
open(portfile, "w").write(str(srv.getsockname()[1]))
c, _ = srv.accept(); f = c.makefile("rwb"); clicked = False
for line in f:
    q = json.loads(line); m = q["method"]; r = {"jsonrpc": "2.0", "id": q["id"], "result": {}}
    if m == "app.windows":
        r["result"] = {"windows": [{"key": 1}] + ([{"key": 2}] if clicked else [])}
    elif m == "input.click":
        clicked = True; r["opened"] = [2]
    elif m == "app.presents":
        r["result"] = {"presents": presents}
    f.write((json.dumps(r) + "\n").encode()); f.flush()
PY
        local n=0
        rm -f "$d/port"
        until [ -s "$d/port" ] || [ $n -ge 50 ]; do sleep 0.1; n=$((n + 1)); done
    }
    stub 3; expect ok      '^rss: stub [0-9]+ [0-9]+$' python3 scripts/windows_rss.py "$(cat "$d/port")" $$ stub 0.3; wait
    stub 0; expect refused 'setup: window 2 presented 0 frames .*\(bound >= 1\)' python3 scripts/windows_rss.py "$(cat "$d/port")" $$ stub 0.3; wait
    rm -rf "$d"
    [ "$fail" -eq 0 ] && echo "windows-rss selftest: ok" || { echo "windows-rss selftest: FAIL" >&2; return 1; }
}
if [ "${1:-}" = --selftest ]; then
    selftest
    exit $?
fi

. scripts/drive_window.sh
LAUNCH="python3 scripts/live/launch.py --script windows-rss"
$LAUNCH --display-only || exit $?

cargo build --release -q -p two-windows --features gpu,agent
out=$(mktemp)
trap 'rm -f "$out"' EXIT
for backend in gpu software; do
    for run in 1 2 3; do
        echo "== $backend, launch $run =="
        $LAUNCH --leg "$backend-$run" --exe target/release/two-windows \
            --env FULGURITE_BACKEND="$backend" --env TWO_WINDOWS_SAME=1 \
            --expect-strategy Boundaries --expect-features shaping --stop quit \
            -- python3 scripts/windows_rss.py {port} {pid} "$backend" | tee -a "$out"
        # Setup: the leg ran on the backend it names.
        line=$(grep -m1 -E '^fulgurite: (gpu \(|software)' "target/live/windows-rss-$backend-$run.log" || true)
        echo "  ..  setup: backend line '$line'"
        case "$backend:$line" in
        gpu:"fulgurite: gpu ("*|software:"fulgurite: software"*) ;;
        *) echo "windows-rss: FAIL -- the $backend leg started on '$line'"; exit 1 ;;
        esac
    done
done

judge "$out"
