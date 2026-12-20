"""M92/T92.80 (R-g-gpu-2): `just device-lost`'s `two-windows` leg. See
scripts/device_lost.sh.

`examples/two-windows`, a DEBUG build on the GPU with
FULGURITE_GPU_LOSE_AFTER=40: the list (window 1) opens the detail
(window 2), both on one shared context, and both are read back with
`xwd -id` while on the GPU. Then the list's `#bump` is clicked until the
switch destroys the device (each click presents the list). After the
loss:

- each surface was configured with a frame latency of 1, the default
  since T92.81 (R-g-gpu-12), as its backend line says;
- the log says each window moved, two lines, and the switch fired once;
- `app.presents` names the software backend for **both** windows, the
  detail included, which presented nothing when the device went (a loss
  is the context's, and every window on it moves);
- each window's next frame, read back with `xwd -id`, is drawn: the
  pixels that are not the page colour are printed beside a bound, and the
  pixel at its `#swatch` centre is its own program's `ImageId(0)` colour,
  so each window's images came back from the lost backend;
- a click on the list's `#bump` still counts, and the list the X server
  shows changes.
"""
import ctypes, ctypes.util, json, socket, struct, subprocess, sys, tempfile, time

from PIL import Image

port, pid, log_path = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3]
LEG = "two-windows"
WINDOWS = {1: "list", 2: "detail"}
# examples/two-windows' `Swatch`: the list's red and the detail's blue.
SWATCH = {1: (0xd0, 0x30, 0x30), 2: (0x20, 0x70, 0xd0)}
# A drawn window: at least this share of its pixels differ from its most
# common colour (the page). Measured on the GPU frames before the loss and
# printed beside it; a blank or one-colour window reads 0.
INK = 0.01

s = socket.create_connection(("127.0.0.1", port), timeout=60)
f = s.makefile("rwb")
n = [0]


def fail(msg):
    sys.exit(f"device-lost[{LEG}]: {msg}")


def call(method, params=None, **top):
    n[0] += 1
    req = {"jsonrpc": "2.0", "id": n[0], "method": method, "params": params or {}}
    req.update(top)
    f.write((json.dumps(req) + "\n").encode())
    f.flush()
    r = json.loads(f.readline())
    if "error" in r:
        fail(f"{method} {top or ''} failed: {r['error']}")
    return r


def log():
    return open(log_path, errors="replace").read()


def x_windows():
    """{key: X id} of this process's two top-level windows, by title."""
    tree = subprocess.run(["xwininfo", "-root", "-tree"], capture_output=True, text=True).stdout
    found = {}
    for line in tree.splitlines():
        parts = line.strip().split(None, 1)
        if len(parts) < 2 or not parts[0].startswith("0x") or "two-windows" not in parts[1]:
            continue
        xid = parts[0]
        name = parts[1].split('":', 1)[0]
        owner = subprocess.run(["xprop", "-id", xid, "_NET_WM_PID"], capture_output=True, text=True).stdout
        if f"= {pid}" not in owner:
            continue
        for key, word in WINDOWS.items():
            if word in name:
                found[key] = xid
    return found


def xwd(xid):
    """One window, read back off the X server -- `scripts/gpu_parity.sh`'s reader."""
    with tempfile.NamedTemporaryFile(suffix=".xwd") as t:
        r = subprocess.run(["xwd", "-id", xid, "-out", t.name], capture_output=True, text=True)
        if r.returncode != 0:
            fail(f"xwd -id {xid} failed: {r.stderr.strip()}")
        d = open(t.name, "rb").read()
    h = struct.unpack(">25I", d[:100])
    hdr, w, ht, bpp, bpl, ncolors = h[0], h[4], h[5], h[11], h[12], h[19]
    px, step = d[hdr + ncolors * 12:], bpp // 8
    img = Image.new("RGB", (w, ht))
    img.putdata([(px[y * bpl + x * step + 2], px[y * bpl + x * step + 1], px[y * bpl + x * step])
                 for y in range(ht) for x in range(w)])
    return img


def raise_window(xid):
    """XRaiseWindow on `xid`: honoured directly with no window manager, and
    passed to one as a request where there is one."""
    x11 = ctypes.CDLL(ctypes.util.find_library("X11"))
    x11.XOpenDisplay.restype = ctypes.c_void_p
    x11.XOpenDisplay.argtypes = [ctypes.c_char_p]
    x11.XRaiseWindow.argtypes = [ctypes.c_void_p, ctypes.c_ulong]
    x11.XSync.argtypes = [ctypes.c_void_p, ctypes.c_int]
    x11.XCloseDisplay.argtypes = [ctypes.c_void_p]
    dpy = x11.XOpenDisplay(None)
    if not dpy:
        fail("setup: XOpenDisplay failed, so window 1 cannot be raised")
    x11.XRaiseWindow(dpy, int(xid, 16))
    x11.XSync(dpy, 0)
    x11.XCloseDisplay(dpy)


def shots(when):
    ids = {}
    deadline = time.time() + 10.0
    while time.time() < deadline:
        ids = x_windows()
        if len(ids) == len(WINDOWS):
            break
        time.sleep(0.25)
    if len(ids) != len(WINDOWS):
        fail(f"setup: {when}, the X server shows windows {sorted(ids)} for pid {pid} (want [1, 2])")
    return {k: xwd(x) for k, x in ids.items()}


def ink(img):
    """The share of `img`'s pixels that are not its most common colour."""
    data = list(img.getdata())
    counts = {}
    for p in data:
        counts[p] = counts.get(p, 0) + 1
    page = max(counts, key=counts.get)
    return (len(data) - counts[page]) / len(data), page


def swatch(k, img, scale):
    b = call("ui.resolve", {"selector": "#swatch"}, window=k)["result"]["bounds"]
    cx, cy = int((b[0] + b[2]) / 2 * scale), int((b[1] + b[3]) / 2 * scale)
    return (cx, cy), img.getpixel((cx, cy))


def presents(k):
    return call("app.presents", window=k)["result"]


bad = []
# Setup: the list started on the GPU, and the detail opens on the same
# context.
lines = [l for l in log().splitlines() if l.startswith("fulgurite: gpu (") or l.startswith("fulgurite: software")]
print(f"  ..  setup: startup line {lines[:1]} (want 'fulgurite: gpu (')")
if not lines or not lines[0].startswith("fulgurite: gpu ("):
    fail(f"setup: the window did not start on the GPU: {lines[:1]}")
opened = call("input.click", {"selector": "#row2"}).get("opened")
print(f"  ..  setup: a click on #row2 opened {opened} (want [2])")
if opened != [2]:
    fail(f"setup: the click on #row2 opened {opened!r}, not window 2")
deadline = time.time() + 10.0
while presents(2)["presents"] < 1 and time.time() < deadline:
    time.sleep(0.05)
time.sleep(0.3)
before_backends = {k: presents(k)["backend"] for k in WINDOWS}
print(f"  ..  setup: backends before the loss {before_backends}")
for k, b in before_backends.items():
    if not (b or "").startswith("gpu ("):
        fail(f"setup: window {k} is not on the GPU before the loss: {b!r}")
# M92/T92.81 (R-g-gpu-12): each surface queues one frame, not wgpu's two.
for k, b in before_backends.items():
    lat = (b or "").rsplit("latency ", 1)[-1] if "latency " in (b or "") else None
    print(f"  ..  window {k}'s surface: frame latency {lat} (want 1, the default since T92.81)")
    if lat != "1":
        bad.append(f"window {k}'s surface queues {lat} frames, not the default 1: {b!r}")
if "(2 surfaces)" not in (before_backends[2] or ""):
    fail(f"setup: window 2 is not the second surface on the list's context: {before_backends[2]!r}")
if "destroying the device" in log():
    fail("setup: the switch fired before both windows were open (raise FULGURITE_GPU_LOSE_AFTER)")
SCALE = call("ui.screenshot", {}, window=1)["result"].get("scale", 1.0)
before = shots("before")
for k, img in before.items():
    share, page = ink(img)
    print(f"  ..  before (GPU): window {k} ({WINDOWS[k]}) {img.size}, {share:.2%} of its pixels off the page {page}")
    if share < INK:
        fail(f"setup: window {k} reads {share:.2%} ink on the GPU before the loss (bound {INK:.0%}): the reader sees nothing")

# The loss: click the list's counter until the switch destroys the device.
clicks = 0
while "destroying the device" not in log() and clicks < 120:
    call("input.click", {"selector": "#bump"}, window=1)
    clicks += 1
    time.sleep(0.05)
if "destroying the device" not in log():
    fail(f"setup: {clicks} clicks and the switch never fired")
deadline = time.time() + 10.0
while log().count("the window moves to:") < 2 and time.time() < deadline:
    time.sleep(0.1)
time.sleep(1.0)
text = log()
moved = text.count("the window moves to:")
fired = text.count("FULGURITE_GPU_LOSE_AFTER: destroying the device")
told = text.count("the GPU device is lost (")
print(f"  ..  the switch fired after {clicks} clicks: fired {fired} (want 1), loss reported {told} (want 1), "
      f"windows moved {moved} (want 2)")
if fired != 1 or told != 1:
    bad.append(f"the switch fired {fired} times and the loss was reported {told} times (want 1 and 1)")
if moved != 2:
    bad.append(f"{moved} windows moved off the lost device (want 2, the idle detail included)")
if "panicked" in text:
    bad.append("a panic is in the log")

after_backends = {k: presents(k)["backend"] for k in WINDOWS}
print(f"  ..  backends after the loss {after_backends} (want software for both)")
for k, b in after_backends.items():
    if not (b or "").startswith("software"):
        bad.append(f"window {k} ({WINDOWS[k]}) is on {b!r} after the loss, not the software canvas")

after = shots("after")
for k in sorted(WINDOWS):
    img = after[k]
    img.save(f"target/live/device-lost-window{k}-after.png")
    before[k].save(f"target/live/device-lost-window{k}-before.png")
    share, page = ink(img)
    at, px = swatch(k, img, SCALE)
    print(f"  ..  after (software): window {k} ({WINDOWS[k]}) {img.size}, {share:.2%} of its pixels off the "
          f"page {page} (bound {INK:.0%}); #swatch centre {at} is {px}, its own {SWATCH[k]}")
    if share < INK:
        bad.append(f"window {k} ({WINDOWS[k]}) is blank after the loss: {share:.2%} ink (bound {INK:.0%})")
    if max(abs(a - c) for a, c in zip(px, SWATCH[k])) > 2:
        bad.append(f"window {k}'s image shows {px} after the loss, not its own program's {SWATCH[k]}")

# The new backend draws input: one more click counts, and the window the
# X server shows changes (an agent click presents through the agent's
# screen, which `app.presents` does not count, so the pixels are read).
# `xwd -id` reads what the screen shows, and with no window manager (a
# `just live` lane's nested Xephyr, M103/T103.4) both windows open at
# +0+0, the detail on top of the list's #count: the click's frame was
# drawn and covered, 0 px changed. So window 1 is raised first, and its
# image taken again once raised.
# The raise exposes what was covered, and the app repaints it; the image is
# read until two reads agree (ceiling 10 s), so that repaint is not taken
# for the click's.
raise_window(x_windows()[1])
prev, deadline = None, time.time() + 10.0
while True:
    cur = shots("window 1 raised")[1]
    if prev is not None and cur.tobytes() == prev.tobytes():
        break
    if time.time() >= deadline:
        fail("setup: window 1's image did not settle within 10 s of raising it")
    prev = cur
    time.sleep(0.2)
after = {1: cur}
c0 = call("ui.resolve", {"selector": "#count"}, window=1)["result"].get("value")
call("input.click", {"selector": "#bump"}, window=1)
# Wait for the condition, not a fixed time (AGENT.md, load-independent
# gates): a fixed 0.5 s read the X window before the software canvas had
# presented under `just live`'s lanes (M103/T103.4), 0 px changed. The
# window is otherwise idle, so only the click's frame can change it.
a = after[1].tobytes()
deadline = time.time() + 10.0
while True:
    c1 = call("ui.resolve", {"selector": "#count"}, window=1)["result"].get("value")
    b = shots("after a click")[1].tobytes()
    changed = sum(1 for i in range(0, len(a), 3) if a[i:i + 3] != b[i:i + 3])
    if (c1 != c0 and changed) or time.time() >= deadline:
        break
    time.sleep(0.1)
print(f"  ..  a click after the loss: #count {c0!r} -> {c1!r}; window 1 changed on {changed} px (want > 0)")
if c0 == c1 or changed == 0:
    bad.append(f"a click after the loss did not count and draw: #count {c0!r} -> {c1!r}, {changed} px changed")

if bad:
    fail("; ".join(bad))
print(f"  ok  {LEG}: the device went after {clicks} clicks, both windows moved to the software canvas "
      f"drawn and with their own images, and input still lands")
