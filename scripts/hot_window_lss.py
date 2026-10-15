"""M91/T91.43 (R-lss-3, R-shell-session-3): a saved `.lss` reaches an
idle window, from the hot library's session, with no input sent.

Against fixtures/hot-window's COPY (`scripts/hot_window_drive.sh`'s `lss`
leg), whose `app.lss` the program reads through `Program::style_lss_by`:

  1. wait for the first hot build to replace the static application, so
     the session drawing is the library's (`session::hot::boot`), which
     R-shell-session-3 found built without `live_lss`;
  2. read `#value`'s bounds, then its `ui.regionHash`, sleep, and read it
     again: the window is idle and the hash is stable (the setup);
  3. edit the copy's `EDIT lss` line -- `#value`'s background -- and send
     NOTHING for SLEEP seconds;
  4. ONE `ui.regionHash` read: it must differ.

**One read after a quiet sleep** (docs/plan-timers-wake.md rule 1): every
agent request ends in a redraw request, so a check that polled would see
a window kept awake by its own reads. `ui.regionHash` reads the frame
already presented and does not pump, so the only thing that can have
redrawn `#value` in step 3 is the window's own `.lss` poll
(`fulgurite_shell::program::LSS_POLL_MS`). After the read, `app.reloads`
must show no swap and no build: a rebuild triggered by the edit would
re-read the file at boot and pass for the wrong reason.

Usage: hot_window_lss.py PORT LSS_PATH
"""
import json, socket, sys, time

port, lss = int(sys.argv[1]), sys.argv[2]
SLEEP = 2.0


def connect():
    for _ in range(100):
        try:
            return socket.create_connection(("127.0.0.1", port), timeout=30)
        except OSError:
            time.sleep(0.1)
    sys.exit("hot-window-lss: no agent endpoint")


s = connect()
f = s.makefile("rwb")
n = [0]


def call(method, params=None):
    n[0] += 1
    f.write((json.dumps({"jsonrpc": "2.0", "id": n[0], "method": method, "params": params or {}}) + "\n").encode())
    f.flush()
    r = json.loads(f.readline())
    if "error" in r:
        sys.exit(f"hot-window-lss: {method} failed: {r['error']}")
    return r["result"]


# 1. The library's session, not the static one.
t0 = time.time()
while True:
    r = call("app.reloads")
    if r["reloads"] >= 1 and not r["building"]:
        break
    if time.time() - t0 > 600:
        sys.exit(f"hot-window-lss: the first hot build never swapped in: {r!r}")
    time.sleep(0.2)
before = r
print(f"hot-window-lss: first hot build swapped in after {time.time() - t0:.1f}s ({before['reloads']} reload(s))")

# 2. The swatch, and a stable hash on an idle window.
b = call("ui.resolve", {"selector": "#value"})["bounds"]
rect = [b[0] + 1, b[1] + 1, b[2] - 1, b[3] - 1]
assert rect[2] > rect[0] and rect[3] > rect[1], f"setup: #value has no area: {b}"
time.sleep(SLEEP)
h0 = call("ui.regionHash", {"rect": rect})
time.sleep(SLEEP)
h0b = call("ui.regionHash", {"rect": rect})
print(f"hot-window-lss: #value {rect}: {h0['hash']} then {h0b['hash']} on an idle window ({h0['pixels']} px)")
assert h0["pixels"] > 0, "setup: the hashed rect holds no pixels"
assert h0["hash"] == h0b["hash"], "setup: #value changed on an idle window, so a change after the edit proves nothing"

# 3. The edit, and silence.
lines = open(lss).read().split("\n")
idx = next(i for i, l in enumerate(lines) if l.rstrip().endswith("/* EDIT lss */"))
lines[idx] = "#value { background: #c2410cff; } /* EDIT lss */"
open(lss, "w").write("\n".join(lines))
t_edit = time.time()
time.sleep(SLEEP)

# 4. One read.
h1 = call("ui.regionHash", {"rect": rect})
quiet = time.time() - t_edit
after = call("app.reloads")
print(f"hot-window-lss: {SLEEP:.1f}s after the edit, no input sent: {h0['hash']} -> {h1['hash']} "
      f"(bound: different; poll every 250 ms); reloads {before['reloads']} -> {after['reloads']}, "
      f"building {after['building']}")
assert after["reloads"] == before["reloads"] and not after["building"], \
    "setup: the .lss edit rebuilt or swapped the library, so the new colour could be the new boot's read"
assert h1["hash"] != h0["hash"], \
    f"a saved .lss did not reach the idle window in {quiet:.1f}s: nothing woke it to re-read the file (R-lss-3)"
print("hot-window-lss: ok -- the hot library's session re-read app.lss on an idle window")
