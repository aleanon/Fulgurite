"""M97/T97.8 (R-k-platform-1): the pointer is kept current under the panic
screen, with real X input.

An agent click posts a host event and never touches the window's own
pointer position (`translate::WindowInput`), so this leg moves and clicks
through XTEST, as a user's mouse does. Steps, each waited for on a
condition with a hang ceiling:
  1. (the timer is off: #ticks does not move until #timer is pressed)
  2. arm site 1 over the agent and real-click #go: the click handler
     panics (app.failure answers);
  3. move the real pointer to #timer under the screen, and press R: the
     retry clears the failure;
  4. arm site 1 again over the agent, so a click on #go would panic again;
  5. a real click with no motion: it must land on #timer (#ticks starts
     counting), not on #go where the pointer was when the panic fired (a
     second failure). Its counting is the leg accepting good input: the
     real pointer reached #timer and its click landed.
  6. M98/T98.4 (R-m-shell-1): arm site 13 over the agent and move the
     real pointer onto #bomb, then ask the agent nothing. The bomb panics
     in `cursor_at` once the pointer has rested (its `Event::Linger`), so
     the frame the hover-intent deadline wakes is the one after which the
     window asks the cursor, and that frame arms no deadline: the screen
     the panic raises is drawn only if the window asks for a frame. Read
     from the window's own pixels (X GetImage), since every agent request
     renders a frame of its own and would draw the screen for it. R
     retries.
Usage: panic_cursor.py PORT STRATEGY. Needs python-xlib (the launcher
script checks, exit 77) and a display with no window manager, since XTEST
moves the display's real pointer (exit 77 otherwise).
"""
import json, shutil, socket, subprocess, sys, time

try:
    from Xlib import X, XK, display
    from Xlib.ext import xtest
except ImportError:
    print("panic-cursor: python-xlib is missing -- skipped (77)")
    sys.exit(77)

port, strategy = int(sys.argv[1]), sys.argv[2]
tag = f"panic-cursor [{strategy}]"
if shutil.which("wmctrl") and subprocess.run(["wmctrl", "-m"], capture_output=True).returncode == 0:
    print(f"{tag}: this display has a window manager; XTEST would move its user's pointer -- skipped (77)")
    sys.exit(77)

s = socket.create_connection(("127.0.0.1", port), timeout=15)
f = s.makefile("rwb")
n = [0]
HANG_S = 60  # docs/results-load-independence.md


def call(method, params=None):
    n[0] += 1
    f.write((json.dumps({"jsonrpc": "2.0", "id": n[0], "method": method, "params": params or {}}) + "\n").encode())
    f.flush()
    r = json.loads(f.readline())
    if "error" in r:
        sys.exit(f"{tag}: {method} failed: {r['error']}")
    return r["result"]


def until(what, ready):
    t0 = time.time()
    while not ready():
        if time.time() - t0 > HANG_S:
            sys.exit(f"{tag}: hung waiting for {what} ({HANG_S} s)")
        time.sleep(0.02)


def ticks():
    return int(call("ui.resolve", {"selector": "#ticks"}).get("value", "0") or 0)


def failure():
    return call("app.failure")["failure"]


d = display.Display()
root = d.screen().root


def find(w):
    try:
        name = w.get_wm_name()
    except Exception:
        name = None
    if name and "panic-app" in str(name):
        return w
    for c in w.query_tree().children:
        r = find(c)
        if r:
            return r
    return None


win = None
until("the window to be mapped", lambda: find(root) is not None)
win = find(root)
t = win.translate_coords(root, 0, 0)
ox, oy = -t.x, -t.y


def centre(sel):
    b = call("ui.getLayout", {"selector": sel})["bounds"]
    return int(ox + (b[0] + b[2]) / 2), int(oy + (b[1] + b[3]) / 2)


def move(x, y):
    xtest.fake_input(d, X.MotionNotify, x=x, y=y)
    d.sync()


def click():
    xtest.fake_input(d, X.ButtonPress, 1)
    xtest.fake_input(d, X.ButtonRelease, 1)
    d.sync()


go, timer = centre("#go"), centre("#timer")
print(f"  ..  window at {(ox, oy)}, #go at {go}, #timer at {timer}")
assert go != timer, f"{tag}: setup: #go and #timer share a centre"

stopped = ticks()
# 2. Arm site 1 over the agent, and real-click #go: the handler panics.
call("input.click", {"selector": "#arm1"})
move(*go)
click()
until("the panic screen (app.failure)", lambda: failure() is not None)
print(f"  ok  a real click on #go panicked: {str(failure())[:80]}")

# 3. Move under the screen, then R.
move(*timer)
win.set_input_focus(X.RevertToParent, X.CurrentTime)
kc = d.keysym_to_keycode(XK.string_to_keysym("r"))
xtest.fake_input(d, X.KeyPress, kc)
xtest.fake_input(d, X.KeyRelease, kc)
d.sync()
until("R to retry (app.failure clears)", lambda: failure() is None)

# 4. Re-arm, over the agent, which does not touch the window's pointer.
call("input.click", {"selector": "#arm1"})

# 5. A click with no motion.
click()
until("the click to land: #ticks counting, or a second panic",
      lambda: ticks() > stopped + 1 or failure() is not None)
again = failure()
after = ticks()
print(f"  ..  after R, a click with no motion: #ticks {stopped} -> {after}, failure {str(again)[:80]}")
assert again is None, (f"{tag}: the click after R landed on #go, where the pointer was when the panic fired, "
                       f"not on #timer where it moved under the screen: {again!r}")
assert after > stopped + 1, f"{tag}: the click after R did not start #timer ({stopped} -> {after})"
click()  # stop the timer again
print(f"  ok  {tag}: the pointer moved under the screen is where the click after R lands")

# 6. Site 13 by the real pointer, the screen read from the window's own
# pixels: no agent call between the motion and the screen.
PANIC_PAGE = (0x1b, 0x1f, 0x2a)


def own_pixel():
    """The window's own pixel at (2, 2), as presented: X GetImage."""
    raw = win.get_image(2, 2, 1, 1, X.ZPixmap, 0xFFFFFFFF).data
    return (raw[2], raw[1], raw[0])


bomb = centre("#bomb")
before = own_pixel()
assert before != PANIC_PAGE, f"{tag}: setup: the window shows the panic page before site 13 is armed"
call("input.click", {"selector": "#arm13"})
move(*bomb)
t0 = time.time()
until("the window to present the panic screen by itself after site 13's cursor_at panicked",
      lambda: own_pixel() == PANIC_PAGE)
print(f"  ok  site 13 by the real pointer at {bomb}: the window drew the screen itself in "
      f"{(time.time() - t0) * 1000:.0f} ms ({before} -> {own_pixel()})")
fail = failure()
assert fail and fail["location"]["line"] and "lib.rs" in fail["location"]["file"], f"{tag}: site 13: {fail!r}"
move(*timer)
win.set_input_focus(X.RevertToParent, X.CurrentTime)
xtest.fake_input(d, X.KeyPress, kc)
xtest.fake_input(d, X.KeyRelease, kc)
d.sync()
until("R to retry after site 13 (app.failure clears)", lambda: failure() is None)
print(f"  ok  {tag}: a cursor_at panic under a still pointer raised a screen the window drew")
