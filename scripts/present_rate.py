"""M91/T91.41's gate (R-winit-5, decided by D7): a tick-driven animation
presents about once per display interval, not as fast as the loop can go.

Launched by `scripts/present_rate.sh` against `examples/showcase`, opened
on its Spinner entry, whose rings advance every tick and change pixels
every frame. Counts from the window's own `app.presents` (answered
without drawing a frame), two reads `SPAN` seconds apart:

    presents per second R (bound B = 1.25 x the display rate D)

softbuffer is not vsynced, so before T91.41 a presented animating frame
asked for the next one at once and the software backend presented as
fast as it could render. A GPU swapchain waits in its present, which is
the accept leg: the same bound, a rate that was already near the display
rate.

Usage: present_rate.py PORT LEG
"""
import json, socket, sys, time

port, leg = int(sys.argv[1]), sys.argv[2]
SPAN = 2.0
s = socket.create_connection(("127.0.0.1", port), timeout=15)
f = s.makefile("rwb")
n = [0]


def call(method, params=None):
    n[0] += 1
    f.write((json.dumps({"jsonrpc": "2.0", "id": n[0], "method": method,
                         "params": params or {}}) + "\n").encode())
    f.flush()
    r = json.loads(f.readline())
    if "result" not in r:
        sys.exit(f"present-rate [{leg}]: {method} failed: {r}")
    return r["result"]


# The window maps and settles; the spinner is already turning.
time.sleep(3.0)
a = call("app.presents")
t0 = time.monotonic()
time.sleep(SPAN)
b = call("app.presents")
el = time.monotonic() - t0
presented = b["presents"] - a["presents"]
skipped = b["skipped"] - a["skipped"]
rate = presented / el
# The GPU leg is the accept leg on a backend whose present waits for the
# display. Without an adapter the window falls back to software, which the
# software leg already measures: say so, and measure nothing here.
if leg == "gpu" and b.get("paced") is not True:
    print(f"present-rate [gpu]: NOT MEASURED -- the window fell back to {b.get('backend')!r} (no adapter on "
          f"this display); the software leg is the gate")
    sys.exit(0)
interval_ms = b.get("interval_ms") or 1000.0 / 60.0
display = 1000.0 / interval_ms
bound = 1.25 * display
print(f"present-rate [{leg}]: backend {b.get('backend', '?')!r}, paced {b.get('paced', '?')}: "
      f"{presented} presents and {skipped} skipped in {el:.2f} s -- presents per second {rate:.1f} "
      f"(bound {bound:.1f} = 1.25 x the display rate {display:.1f})")
# The setup: the spinner must be animating, or a low rate proves nothing.
if presented < 0.5 * display * el:
    sys.exit(f"present-rate [{leg}]: setup: only {presented} presents in {el:.2f} s -- the spinner is not "
             f"animating, so the bound proves nothing")
if rate > bound:
    sys.exit(f"present-rate [{leg}]: {rate:.1f} presents per second, past {bound:.1f}: a tick-driven "
             f"animation presents as fast as the loop can go (R-winit-5)")
print(f"present-rate [{leg}]: ok")
