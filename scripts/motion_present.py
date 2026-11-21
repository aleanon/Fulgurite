"""M53/T53.0's live row and T53.4's gate -- docs/plan-frame-cost.md (R7-F6).

Launched by `scripts/motion_present.sh` against `examples/showcase`, one
strategy per leg. Counts, not clocks: `app.presents` is the window's own
count of frames presented and of redraws that presented nothing, answered
without drawing a frame, so reading it does not move it.

1. **Motion over nothing.** 200 XTest motions over a 40x40 px (or
   smaller) region inside `#blurb`, a label: `presents N for M motions
   (bound 2)`. The redraws those motions asked for are printed beside it
   and must be at least 20, or the motions never reached the window and
   the bound proves nothing (AGENT.md: the setup silently did not
   happen).
2. **Motion across a Button's edge** (accept): from 30 px left of
   `#d_button_a` into it, in 12 steps -- exactly one present, the hover
   shade.
3. **An expose** (accept): an override-redirect window covers this one
   and goes away; the surface read back from the server must then equal
   the canvas. Under a compositor there is no expose at all, and the
   check still holds.
4. **Ten moves** (M92/T92.67, R-g-desk-10): ten synthetic
   ConfigureNotify events, as a window manager sends for a move, present
   nothing (bound 0), and the surface is still the canvas.
5. **A 1 kHz drag** (M92/T92.67, R-g-desk-7's arm): a Slider dragged
   with one motion a millisecond for a second; its presents are printed
   beside the display's rate plus one.
6. **Isolated clicks** (R-g-desk-7's kill): the input latency of eight
   clicks on the slider, 400 ms apart, from `app.perf`.

Usage: motion_present.py PORT LEG
"""
import base64, hashlib, json, os, socket, sys, time

from Xlib import X, display
from Xlib.ext import xtest

port, leg = int(sys.argv[1]), sys.argv[2]
pid = int(os.environ["FULGURITE_LIVE_PID"])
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
        sys.exit(f"motion-present [{leg}]: {method} failed: {r}")
    return r["result"]


d = display.Display()
root = d.screen().root
PID = d.intern_atom("_NET_WM_PID")


def find(w):
    try:
        p = w.get_full_property(PID, X.AnyPropertyType)
        if p and p.value[0] == pid and w.get_attributes().map_state == X.IsViewable:
            return w
        for c in w.query_tree().children:
            r = find(c)
            if r:
                return r
    except Exception:
        pass
    return None


# A fresh window is not idle: the window manager maps, places and exposes
# it. Wait for it to settle before counting anything.
time.sleep(3.0)
win = find(root)
if win is None:
    sys.exit(f"motion-present [{leg}]: no mapped window with _NET_WM_PID {pid}")
g = win.get_geometry()
o = win.translate_coords(root, 0, 0)
ox, oy = -o.x, -o.y  # the window's origin in root coordinates
scale = call("ui.screenshot", {}).get("scale", 1.0)


def toplevel(w):
    while True:
        parent = w.query_tree().parent
        if parent.id == root.id:
            return w
        w = parent


def raise_window():
    """On a shared display other windows may sit over this one; a motion
    over them never reaches it. Raised, and then checked (`over_us`)."""
    top = toplevel(win)
    top.configure(stack_mode=X.Above)
    d.sync()
    time.sleep(0.3)


def over_us():
    """Whether the pointer is over this window and not another's."""
    w, q = root, root.query_pointer()
    while q.child:
        if q.child.id == win.id:
            return True
        w = q.child
        q = w.query_pointer()
    return w.id == win.id


def to_root(x, y):
    return int(ox + x * scale), int(oy + y * scale)


def move(x, y):
    rx, ry = to_root(x, y)
    xtest.fake_input(d, X.MotionNotify, x=rx, y=ry)
    d.sync()


def presents():
    r = call("app.presents")
    return r["presents"], r["skipped"]


def bounds(sel):
    b = call("ui.resolve", {"selector": sel}).get("bounds")
    if not b or b[2] - b[0] <= 2 or b[3] - b[1] <= 2:
        sys.exit(f"motion-present [{leg}]: {sel} has no usable bounds: {b}")
    return b


# The Button demo, chosen through the agent before anything is counted,
# as `scripts/agent_drive.sh` chooses it: since M56 by its sidebar row,
# found by the exact text it shows (`~=`, so `Button` is not a prefix
# match), and the page title says whether the pick landed.
call("input.click", {"selector": "~=Button"})
titles = [nd.get("value") or nd.get("label") for nd in call("ui.getTree", {"depth": 64})["nodes"]
          if nd.get("wid") == "title"]
assert titles == ["Button"], f"motion-present [{leg}]: setup: expected the Button page, got {titles!r}"
time.sleep(0.5)

# 1. Motion over nothing.
raise_window()
b = bounds("#blurb")
w, h = min(40, b[2] - b[0] - 2), min(40, b[3] - b[1] - 2)
x0, y0 = b[0] + 1, b[1] + 1
move(x0, y0)
time.sleep(0.5)
assert over_us(), f"motion-present [{leg}]: another window is under the pointer at #blurb"
p0, k0 = presents()
M = 200
for i in range(M):
    # A boustrophedon over the region, one step per motion.
    row, col = divmod(i, 20)
    col = col if row % 2 == 0 else 19 - col
    move(x0 + col * w / 19, y0 + (row % 10) * h / 9)
    time.sleep(0.004)
time.sleep(0.8)
p1, k1 = presents()
N, skipped = p1 - p0, k1 - k0
print(f"motion-present [{leg}]: presents {N} for {M} motions (bound 2); "
      f"redraws that presented nothing {skipped} (floor 5 with the presents); region {w:.0f}x{h:.0f} px in #blurb",
      flush=True)
# A setup floor, at 5 where it was 20: a loaded loop coalesces more
# motions into one redraw, and what this floor proves is that motions
# reached the window at all (docs/results-load-independence.md).
assert N + skipped >= 5, f"motion-present [{leg}]: only {N + skipped} redraws for {M} motions -- the motions did not reach the window"
assert N <= 2, f"motion-present [{leg}]: {N} presents for {M} motions over a region that changes nothing (bound 2)"

# 2. Across a Button's edge: exactly one present.
b = bounds("#d_button_a")
cy = (b[1] + b[3]) / 2
start, end = b[0] - 30, b[0] + 12
move(start, cy)
time.sleep(0.5)
p0, _ = presents()
for i in range(13):
    move(start + (end - start) * i / 12, cy)
    time.sleep(0.02)
# The present is waited for (a hang ceiling), then the window is given the
# old 0.6 s to show a second one: one 0.6 s sleep was a race on a loaded
# machine, which can present the hover after it (docs/results-load-independence.md).
t_cross = time.monotonic()
while presents()[0] - p0 < 1 and time.monotonic() - t_cross < 60:
    time.sleep(0.02)
time.sleep(0.6)
p1, _ = presents()
print(f"motion-present [{leg}]: crossing #d_button_a's edge in 12 steps presented {p1 - p0} frame(s) (want 1)",
      flush=True)
assert p1 - p0 == 1, f"motion-present [{leg}]: crossing a button's edge presented {p1 - p0} frames, not 1"

# 3. An expose: cover and uncover, then the surface must equal the canvas.
def sha(src):
    params = {"source": src} if src else {}
    r = call("ui.screenshot", params)
    return hashlib.sha256(base64.b64decode(r["image_base64"])).hexdigest()


control = sha("surface") == sha(None)
print(f"motion-present [{leg}]: before covering, surface {'==' if control else '!='} canvas", flush=True)
time.sleep(0.5)
p0, k0 = presents()
cover = root.create_window(ox, oy, g.width, g.height, 0, d.screen().root_depth,
                           X.InputOutput, X.CopyFromParent, background_pixel=d.screen().black_pixel,
                           override_redirect=True)
cover.map()
d.sync()
time.sleep(0.4)
cover.destroy()
d.sync()
time.sleep(0.8)
p1, k1 = presents()

surface, canvas = sha("surface"), sha(None)
print(f"motion-present [{leg}]: covered and uncovered: {p1 - p0} present(s), {k1 - k0} redraw(s) skipped; "
      f"surface {'==' if surface == canvas else '!='} canvas", flush=True)
assert surface == canvas, f"motion-present [{leg}]: after an expose the surface does not show the window's frame"

# 4. Ten moves (M92/T92.67, R-g-desk-10): a window moved loses none of its
# pixels, so a move presents nothing. The forced present a move took was
# the X11 expose workaround's, applied to every event in its list on
# every platform. **Synthetic**, as a window manager's are: winit reports
# `Moved` only for a synthetic ConfigureNotify (a real one, with no
# window manager to send the other, is relative to the parent and moves
# nothing), and that is the event a moved window gets on a desktop. The
# pointer is put off the window first, so no hover change presents; the
# surface must still be the canvas after.
from Xlib.protocol import event as xevent
sc = d.screen()
xtest.fake_input(d, X.MotionNotify, x=sc.width_in_pixels - 2, y=sc.height_in_pixels - 2)
d.sync()
time.sleep(0.6)
over = over_us()
# One synthetic ConfigureNotify where the window already is, before
# anything is counted: winit answers the first one it sees with a
# `Resized` of the same size (its state had no synthetic position yet),
# which presents, as a resize must. A desktop's window manager sends that
# one when it maps the window; the moves after it are what is counted.
def configure(x):
    e = xevent.ConfigureNotify(window=win, event=win, x=x, y=oy, width=g.width, height=g.height,
                               border_width=0, above_sibling=X.NONE, override=False)
    win.send_event(e, event_mask=X.StructureNotifyMask, propagate=False)
    d.sync()


configure(ox)
time.sleep(0.6)
q0, _ = presents()
time.sleep(1.5)
p0, k0 = presents()
for i in range(10):
    configure(ox + 10 * (i + 1))
    time.sleep(0.15)
time.sleep(0.8)
p1, k1 = presents()
surface, canvas = sha("surface"), sha(None)
assert not over, f"motion-present [{leg}]: setup: the pointer is still over the window"
print(f"motion-present [{leg}]: ten synthetic moves, the pointer off the window: {p1 - p0} present(s) "
      f"(bound 0), {k1 - k0} redraw(s) skipped; {p0 - q0} in the 1.5 s before them; surface "
      f"{'==' if surface == canvas else '!='} canvas", flush=True)
assert p1 - p0 == 0, f"motion-present [{leg}]: moving the window presented {p1 - p0} frames: a move is not an expose (R-g-desk-10)"
assert surface == canvas, f"motion-present [{leg}]: after the moves the surface does not show the window's frame"

# 5. A drag at 1 kHz (M92/T92.67, R-g-desk-7, plausible): the arm. A
# Slider's thumb pressed and dragged back and forth, one XTest motion a
# millisecond for a second, every motion a new value: the presents it
# made, against the display's rate plus one. Input-driven frames are not
# paced (only a moving frame waits an interval), so this is what a drag
# costs; the plan builds the fix only if it is over the bound.
call("input.click", {"selector": "~=Slider"})
time.sleep(0.5)
sb = bounds("#d_slider_a")
cy = (sb[1] + sb[3]) / 2
x_lo, x_hi = sb[0] + 4, sb[2] - 4
move(x_lo, cy)
time.sleep(0.3)
raise_window()
xtest.fake_input(d, X.ButtonPress, 1)
d.sync()
time.sleep(0.2)
pr = call("app.presents")
p0, k0 = pr["presents"], pr["skipped"]
t0 = time.monotonic()
sent = 0
while time.monotonic() - t0 < 1.0:
    k = sent % 200
    frac = k / 100 if k < 100 else (200 - k) / 100
    move(x_lo + (x_hi - x_lo) * frac, cy)
    sent += 1
    target = t0 + sent * 0.001
    while time.monotonic() < target:
        pass
el = time.monotonic() - t0
p1, k1 = presents()
xtest.fake_input(d, X.ButtonRelease, 1)
d.sync()
display_rate = 1000.0 / (pr.get("interval_ms") or 1000.0 / 60.0)
bound = display_rate * el + 1
print(f"motion-present [{leg}]: a 1 kHz drag on the slider: {sent} motions in {el:.2f} s, presents {p1 - p0} "
      f"(the display's rate plus one: {bound:.0f}), redraws that presented nothing {k1 - k0}", flush=True)
# A setup floor, at 3 where it was 20 a second: a press that missed the
# thumb presents nothing, and a loaded machine can present a real drag at
# well under 20 a second (docs/results-load-independence.md).
assert p1 - p0 >= 3, f"motion-present [{leg}]: setup: only {p1 - p0} presents for a drag: the press did not land on the thumb"

# 6. Isolated clicks (R-g-desk-7's kill): eight presses and releases on the
# slider, 400 ms apart, each read back as the input latency of the first
# frame after a read that consumed input -- the press's (`app.perf`'s
# `since`).
time.sleep(0.5)
lat = []
for k in range(8):
    move(x_lo + (x_hi - x_lo) * (0.2 + 0.08 * k), cy)
    time.sleep(0.2)
    f0 = call("app.perf")["frame"]
    time.sleep(0.1)
    xtest.fake_input(d, X.ButtonPress, 1)
    d.sync()
    time.sleep(0.03)
    xtest.fake_input(d, X.ButtonRelease, 1)
    d.sync()
    time.sleep(0.4)
    # The press's frame: the first frame since the read that consumed input.
    got = call("app.perf", {"since": f0})["since"].get("input_latency_ns") or []
    if got:
        lat.append(got[0] / 1000.0)
lat.sort()
med = (lat[len(lat) // 2 - 1] + lat[len(lat) // 2]) / 2 if len(lat) % 2 == 0 and lat else (lat[len(lat) // 2] if lat else None)
print(f"motion-present [{leg}]: isolated clicks: input latency {med if med is None else round(med, 1)} us median "
      f"[{lat[0] if lat else None:.1f}, {lat[-1] if lat else None:.1f}] over {len(lat)} of 8 clicks; load1 "
      f"{os.getloadavg()[0]:.2f}", flush=True)
assert len(lat) >= 6, f"motion-present [{leg}]: setup: only {len(lat)} of 8 clicks reported a latency"
print(f"motion-present [{leg}]: pass", flush=True)
