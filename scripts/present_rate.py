"""M91/T91.41's gate (R-winit-5, decided by D7): a tick-driven animation
presents about once per display interval, not as fast as the loop can go.

Launched by `scripts/present_rate.sh` against `examples/showcase`, opened
on its Spinner entry, whose rings advance every tick and change pixels
every frame. Counts from the window's own `app.presents` (answered
without drawing a frame), two reads `SPAN` seconds apart:

    presents per second R (bound B = 1.25 x the display rate D)

softbuffer is not vsynced, so before T91.41 a presented animating frame
asked for the next one at once and the software backend presented as
fast as it could render. T91.41 left the GPU backend asking at once, on
the reasoning that a swapchain waits in its present; its FIFO waits only
for vblanks the display server delivers, and Xephyr delivers none, so the
GPU leg read 110.7 presents a second there until T91.85 (R-close-7) put
every backend on the same display-interval deadline. Both legs hold the
same bound.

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
# Each leg runs a build with that one backend (M92/T92.22), so the software
# leg on anything else is a failure of the setup.
if leg == "software" and not str(b.get("backend") or "").startswith("software"):
    sys.exit(f"present-rate [software]: setup: the software-only build drew on {b.get('backend')!r}")
# The GPU leg measures the GPU backend. A window on the software canvas
# (the GPU-only build cannot fall back to it, so this is a build that is
# not the one the script says) measured nothing this leg
# claims, so it is a SKIP (77, M43 §2), which fails unless
# FULGURITE_ALLOW_SKIP=1. It exited 0 here once, and its build line had no
# `gpu` feature, so the leg never ran on a GPU and read as a pass
# (M91/T91.41, found at the coordinator's check of Phase G).
if leg == "gpu" and not str(b.get("backend") or "").startswith("gpu"):
    print(f"present-rate [gpu]: NOT MEASURED -- the window fell back to {b.get('backend')!r}; "
          f"skipped (77)")
    sys.exit(77)
interval_ms = b.get("interval_ms") or 1000.0 / 60.0
display = 1000.0 / interval_ms
bound = 1.25 * display
print(f"present-rate [{leg}]: backend {b.get('backend', '?')!r}: "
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
