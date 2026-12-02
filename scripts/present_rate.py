"""M91/T91.41's gate (R-winit-5, decided by D7): a tick-driven animation
presents about once per display interval, not as fast as the loop can go.

Launched by `scripts/present_rate.sh` against `examples/showcase`, opened
on its Spinner entry, whose rings advance every tick and change pixels
every frame. Counts from the window's own `app.presents` (answered
without drawing a frame), two reads `SPAN` seconds apart:

    presents per second R (bound B = 1.25 x the display rate D)

D is the window's own answer, so its interval is held to 4 to 50 ms
first, independently of the window (M95/T95.15, R-i-gates-5).

softbuffer is not vsynced, so before T91.41 a presented animating frame
asked for the next one at once and the software backend presented as
fast as it could render. T91.41 left the GPU backend asking at once, on
the reasoning that a swapchain waits in its present; its FIFO waits only
for vblanks the display server delivers, and Xephyr delivers none, so the
GPU leg read 110.7 presents a second there until T91.85 (R-close-7) put
every backend on the same display-interval deadline. Both legs hold the
same bound.

**Covered, on the software leg** (M92/T92.67, R-g-desk-6). An
override-redirect window is mapped over the whole of the animating one, as
R-g-close-7 found Xephyr reports (a VisibilityNotify, fully obscured,
which winit turns into `Occluded(true)`). The setup is asserted first:
`app.presents` counts the occlusions the window received. Then

    covered: presents N in S s (bound 0)

and, with the cover gone, the presents resume at the display's rate and
the first one copies the whole surface (`uncover_copied_px` against
`window_px`). Before T92.67 pacing ignored visibility and the covered
window presented at the display rate.

Usage: present_rate.py PORT LEG
"""
import json, os, socket, sys, time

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
# The bound is computed from the interval the window under test reports --
# the one its pacer paces by -- so a wrong interval moves the rate and the
# bound together. It is held to a range no real display leaves, 4 ms (250
# Hz) to 50 ms (20 Hz), independently of the window (M95/T95.15,
# R-i-gates-5): `display_interval` divided by ten read 600 presents
# a second allowed, 251 measured, and passed.
INTERVAL_MS = (4.0, 50.0)
print(f"present-rate [{leg}]: the window's display interval {interval_ms:.2f} ms "
      f"(range {INTERVAL_MS[0]:.0f} to {INTERVAL_MS[1]:.0f} ms)")
if not INTERVAL_MS[0] <= interval_ms <= INTERVAL_MS[1]:
    sys.exit(f"present-rate [{leg}]: the window paces by a {interval_ms:.2f} ms display interval, outside "
             f"{INTERVAL_MS[0]:.0f} to {INTERVAL_MS[1]:.0f} ms -- a wrong interval raises the bound with the rate, "
             f"so the bound proves nothing (R-i-gates-5)")
# The setup: the spinner must be animating, or a low rate proves nothing.
# **A tenth of the display rate**, where it was half: a still spinner
# presents nothing, and a loaded machine can hold a running one under half
# (docs/results-load-independence.md). The ceiling below is what is
# judged, and load can only lower a rate.
FLOOR = 0.1
if presented < FLOOR * display * el:
    sys.exit(f"present-rate [{leg}]: setup: only {presented} presents in {el:.2f} s -- the spinner is not "
             f"animating, so the bound proves nothing")
if rate > bound:
    sys.exit(f"present-rate [{leg}]: {rate:.1f} presents per second, past {bound:.1f}: a tick-driven "
             f"animation presents as fast as the loop can go (R-winit-5)")


def covered_leg():
    """Cover the window, count, uncover, count again."""
    sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "live"))
    from xcover import Cover
    cover = Cover(int(os.environ["FULGURITE_LIVE_PID"]))
    cover.on()
    time.sleep(1.0)
    a = call("app.presents")
    occ = a.get("occlusions")
    print(f"present-rate [{leg}]: covered: occlusions the window received {occ if occ is not None else 'absent'} "
          f"(setup: at least 1), visible {a.get('visible')}", flush=True)
    span = 5.0
    t0 = time.monotonic()
    time.sleep(span)
    b = call("app.presents")
    el = time.monotonic() - t0
    covered = b["presents"] - a["presents"]
    print(f"present-rate [{leg}]: covered: presents {covered} in {el:.2f} s (bound 0); "
          f"skipped {b['skipped'] - a['skipped']}", flush=True)
    cover.off()
    time.sleep(1.0)
    c = call("app.presents")
    t1 = time.monotonic()
    time.sleep(SPAN)
    e = call("app.presents")
    back = (e["presents"] - c["presents"]) / (time.monotonic() - t1)
    print(f"present-rate [{leg}]: uncovered: presents per second {back:.1f} (floor {FLOOR * display:.1f}); "
          f"the first present copied {e.get('uncover_copied_px')} px of the window's {e.get('window_px')} "
          f"(want all)", flush=True)
    if occ is None or occ < 1:
        sys.exit(f"present-rate [{leg}]: setup: the window did not report an occlusion while covered, so the "
                 f"covered count proves nothing")
    if covered > 0:
        sys.exit(f"present-rate [{leg}]: a covered window presented {covered} frames in {el:.2f} s: pacing ignores "
                 f"visibility (R-g-desk-6)")
    if back < FLOOR * display:
        sys.exit(f"present-rate [{leg}]: uncovered, the window presented {back:.1f} a second: it did not resume")
    if e.get("uncover_copied_px") != e.get("window_px"):
        sys.exit(f"present-rate [{leg}]: the first present after the cover went copied "
                 f"{e.get('uncover_copied_px')} px of {e.get('window_px')}: not the whole surface")


if leg == "software":
    covered_leg()
print(f"present-rate [{leg}]: ok")
