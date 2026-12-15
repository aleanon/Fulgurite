"""M89b/T89.9: one launch of `just windows-rss`. See scripts/windows_rss.sh.

`VmRSS` of `examples/two-windows` (release, the GPU or the software
backend as the leg's FULGURITE_BACKEND says) 4 s after the process started
with one window, then 4 s after a click on `#row2` opened the second --
`docs/results-gpu.md` §5's method (`VmRSS` from `/proc/<pid>/status`,
4 s in), applied once per window. Prints one machine-readable line,
`rss: <leg> <kB with one window> <kB with two>`, which the shell script
takes the median of over three launches.

The second window is the list's content again (`TWO_WINDOWS_SAME`,
M102/T102.14), so its delta is a window's cost and not the fallback faces
the detail's Arabic label loads; the drive checks its title.

The second window must have **presented** before its 4 s are counted
(M91, R-l-34): the poll for its first present used to time out in
silence, and a window with no surface yet reads a low `VmRSS`, which is
a low GPU share and a K89b that "holds". A fourth argument shortens the
4 s, for `windows_rss.sh --selftest`'s stub agent only.
"""
import json, os, socket, sys, time

port, pid, leg = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3]
SETTLE = float(sys.argv[4]) if len(sys.argv) > 4 else 4.0
s = socket.create_connection(("127.0.0.1", port), timeout=60)
f = s.makefile("rwb")
n = [0]


def call(method, params=None, **top):
    n[0] += 1
    req = {"jsonrpc": "2.0", "id": n[0], "method": method, "params": params or {}}
    req.update(top)
    f.write((json.dumps(req) + "\n").encode())
    f.flush()
    r = json.loads(f.readline())
    if "error" in r:
        sys.exit(f"windows-rss[{leg}]: {method} failed: {r['error']}")
    return r


def rss_kb():
    for line in open(f"/proc/{pid}/status"):
        if line.startswith("VmRSS:"):
            return int(line.split()[1])
    sys.exit(f"windows-rss[{leg}]: no VmRSS for pid {pid}")


def age_s():
    """Seconds since the process started, from /proc (clock ticks)."""
    start = int(open(f"/proc/{pid}/stat").read().rsplit(")", 1)[1].split()[19])
    up = float(open("/proc/uptime").read().split()[0])
    return up - start / os.sysconf("SC_CLK_TCK")


time.sleep(max(0.0, SETTLE - age_s()))
keys = [w["key"] for w in call("app.windows")["result"]["windows"]]
if keys != [1]:
    sys.exit(f"windows-rss[{leg}]: setup: app.windows {keys} before the click (want [1])")
one, at = rss_kb(), age_s()
# `opened` is a top-level member of the click's reply (M89/T89.3).
opened = call("input.click", {"selector": "#row2"}).get("opened")
t = time.time()
if opened != [2]:
    sys.exit(f"windows-rss[{leg}]: setup: the click on #row2 opened {opened!r} (want [2])")
# The second window's first present, then the rest of its 4 s.
presents = 0
while True:
    presents = call("app.presents", window=2)["result"]["presents"]
    if presents >= 1 or time.time() - t >= SETTLE:
        break
    time.sleep(0.05)
if presents < 1:
    sys.exit(f"windows-rss[{leg}]: setup: window 2 presented {presents} frames in {time.time() - t:.1f} s "
             f"(bound >= 1) -- its VmRSS would be read before its surface exists")
print(f"  ..  {leg}: window 2 first presented {time.time() - t:.2f} s after the click ({presents} presents, bound >= 1)")
time.sleep(max(0.0, SETTLE - (time.time() - t)))
wins = call("app.windows")["result"]["windows"]
keys = [w["key"] for w in wins]
if keys != [1, 2]:
    sys.exit(f"windows-rss[{leg}]: setup: app.windows {keys} after the click (want [1, 2])")
# The second window is the first's content again (M102/T102.14,
# R-g-close-19): the detail lays Arabic out, which loads fallback faces the
# list never needs, so its delta was not what a second window costs. The
# stub agent of `--selftest` answers no title, and is not asked.
title = next((w.get("title") for w in wins if w["key"] == 2), None)
if leg != "stub" and title != "two-windows — list again":
    sys.exit(f"windows-rss[{leg}]: setup: window 2 is {title!r}, not the list again "
             f"(TWO_WINDOWS_SAME did not reach the process?)")
two = rss_kb()
print(f"  ..  {leg}: VmRSS {one} kB with one window ({at:.1f} s in), "
      f"{two} kB with two (4 s after the open); delta {two - one} kB")
print(f"rss: {leg} {one} {two}")
