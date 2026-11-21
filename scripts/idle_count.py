"""M47/T47.8: what an idle window costs, in counts -- docs/results-frame-cost.md, "Idle".

Launched by `scripts/idle_count.sh` against `examples/tasks-demo`. Two
phases, each ONE read before and ONE read after a sleep with no RPC
traffic (docs/plan-timers-wake.md rule 1: a read asks for a frame, so a
polled window is never idle):

  still -- nothing scheduled;
  timer -- the 120 ms subscription on (T47.1 makes its deadline a frame).

Both window phases are judged (M91/T91.52): still draws 0 frames and
wakes its loop for little but the two reads; the timer draws between
one and two frames a period. Exit 1 when either fires.

Per phase: frames drawn (the agent's frame counter, less the first read's
own frame), wakes of the event-loop thread (its **voluntary** context
switches from /proc: each is the thread blocking again after a wake),
context switches of the whole process, and threads alive / threads created
(distinct task ids seen). Counts, not clocks: none of these moves with
machine load the way a microsecond does.

**Involuntary switches are printed and not counted** (M92/T92.0). Until
then a wake was the sum of both counters, and an involuntary switch is the
scheduler taking the core from a running thread: it counts how busy the
machine is. Beside other builds the live-.lss leg read 65 against 63 with
61 voluntary and 4 involuntary (docs/results-frame-cost.md, "Idle"). Every
leg prints both, and the time of each counter read, so a run sitting on
its bound shows which of the two it was.
Usage: idle_count.py PORT SECONDS [daemon-still|daemon-timer|lss-still]

**The daemon leg** (M89/T89.6, K89d in docs/plan-windows.md) runs one
phase against `examples/daemon`, which has no window: `daemon-still`
against `daemon --still` (no deadline at all) and `daemon-timer` against
`daemon --steady` (its 120 ms deadline, nothing else). Its frames are the
windowless session's. K89d is judged here and exits 1 when it fires: an
idle daemon draws 0 frames and its loop thread wakes for nothing but the
two reads' own (2, as a still window's do, docs/results-windows.md
T89.0), and a ticking one runs at most one windowless frame a period --
periods + 1 over the interval, since one of N.x periods holds N + 1
deadlines.

**Known to fire on a shared desktop**, until winit fixes
https://github.com/rust-windowing/winit/issues/4755: winit's X11 backend
wakes a windowless loop on every input anywhere on the screen
(docs/results-windows.md, "K89d on a shared desktop"). So on a display with
an EWMH window manager -- someone's desktop -- a still daemon's wakes over
the bound print `K89d KNOWN` and exit 0. Its frames stay strict there, and
a display with no window manager (Xephyr, Xvfb, `just ci`) is strict on
both. Remove `shared_desktop` with the winit release that fixes #4755.
"""
import json, os, shutil, socket, subprocess, sys, time

port, secs = int(sys.argv[1]), float(sys.argv[2])
pid = os.environ["FULGURITE_LIVE_PID"]
s = socket.create_connection(("127.0.0.1", port), timeout=15)
f = s.makefile("rwb")
n = [0]


def call(method, params=None):
    n[0] += 1
    f.write((json.dumps({"jsonrpc": "2.0", "id": n[0], "method": method,
                         "params": params or {}}) + "\n").encode())
    f.flush()
    r = json.loads(f.readline())
    if "error" in r:
        sys.exit(f"idle-count: {method} failed: {r['error']}")
    return r["result"]


def switches2(tid):
    """(voluntary, involuntary) context switches of one thread. A voluntary
    switch is the thread blocking, so each one is a wake that ended; an
    involuntary one is the scheduler taking the core from a thread that was
    running, which says how busy the machine is and nothing about the loop."""
    st = open(f"/proc/{pid}/task/{tid}/status").read()
    v = {l.split(":")[0]: int(l.split()[1]) for l in st.splitlines()
         if l.startswith(("voluntary_ctxt_switches", "nonvoluntary_ctxt_switches"))}
    return v["voluntary_ctxt_switches"], v["nonvoluntary_ctxt_switches"]


def switches(tid):
    return sum(switches2(tid))


T0 = time.monotonic()


def now():
    """Seconds since this script started, on the monotonic clock."""
    return time.monotonic() - T0


def sample():
    tids = os.listdir(f"/proc/{pid}/task")
    total = 0
    for t in tids:
        try:
            total += switches(t)
        except OSError:
            pass
    # Each quantity is read between two clock reads (M92/T92.0): the
    # interval a difference of two samples covers is known from these, not
    # from the sleep between the samples.
    f0 = now()
    frame = call("app.diagnostics")["frame"]
    f1 = now()
    c0 = now()
    vol, invol = switches2(pid)
    c1 = now()
    return {"frame": frame, "f0": f0, "f1": f1, "vol": vol, "invol": invol,
            "c0": c0, "c1": c1, "proc": total, "tids": set(tids)}


def phase(name, periods_of=None, settle=1.0):
    time.sleep(settle)
    a = sample()
    seen = set(a["tids"])
    t0 = time.time()
    # Sample the task list, not the window, while it sleeps: /proc reads
    # do not reach the application.
    while time.time() - t0 < secs:
        time.sleep(0.05)
        seen |= set(os.listdir(f"/proc/{pid}/task"))
    el = time.time() - t0
    b = sample()
    frames = b["frame"] - a["frame"] - 1  # the first read's own frame
    vol, invol = b["vol"] - a["vol"], b["invol"] - a["invol"]
    loop = vol  # a wake is a voluntary switch; the module doc says why
    proc = b["proc"] - a["proc"]
    created = len(seen - a["tids"])
    # **Periods come from the reads' own timestamps, not from `el`**
    # (M92/T92.0 (b)). The second sample lists the tasks, reads every
    # thread's status and makes an RPC before it reads the loop thread's
    # counter, all after `el` was taken; a poll or a deadline that landed
    # there was counted with no period to answer for it, which is one over
    # a bound with no slack. The span runs from just before the first read
    # to just after the second, so nothing counted lies outside it. Frames
    # and wakes are read at different moments, so each has its own.
    span = b["c1"] - a["c0"]
    fspan = b["f1"] - a["f0"]
    periods = int(span * 1000 // periods_of) if periods_of else 0
    fperiods = int(fspan * 1000 // periods_of) if periods_of else 0
    due = f", {periods} periods of {periods_of} ms" if periods_of else ""
    print(f"idle-count [{name}]: {el:.1f} s{due}: frames {frames}, loop-thread wakes {loop}, "
          f"process context switches {proc}, threads alive {len(b['tids'])}, created {created}")
    # M92/T92.0 (a): the two counters apart, and when each was read. The
    # voluntary count is what the bounds judge; a run on or over its bound
    # says here what the scheduler added and how much counted time lay
    # outside the sleep.
    print(f"idle-count [{name}]: loop-thread switches voluntary {vol} (judged), involuntary "
          f"{invol} (not counted); counters read at +{a['c0']:.3f} s and +{b['c1']:.3f} s "
          f"(span {span:.3f} s; the sleep measured {el:.3f} s, so {1000 * (span - el):.0f} ms "
          f"of counted time is outside it); frames read over {fspan:.3f} s; "
          f"load {os.getloadavg()[0]:.2f}")
    return {"frames": frames, "loop": loop, "invol": invol, "periods": periods, "fperiods": fperiods}


def shared_desktop():
    """Whether an EWMH window manager answers on this display: someone's
    desktop, where input reaches every winit loop (winit#4755), rather
    than a private one nobody types on."""
    return bool(shutil.which("wmctrl")) and subprocess.run(
        ["wmctrl", "-m"], capture_output=True).returncode == 0


# The daemon leg (M89/T89.6): one phase, no toggles, K89d judged.
leg = sys.argv[3] if len(sys.argv) > 3 else None
if leg == "daemon-still":
    r = phase("daemon still", settle=2.0)
    print(f"idle-count [daemon still]: K89d -- frames {r['frames']} (bound 0), loop-thread wakes "
          f"{r['loop']} (bound 2: the two reads' own)")
    if r["frames"] == 0 and r["loop"] > 2 and shared_desktop():
        print("idle-count: K89d KNOWN -- the still daemon woke on a shared desktop: winit wakes a "
              "windowless loop on every input on the screen "
              "(https://github.com/rust-windowing/winit/issues/4755); not a verdict here, "
              "strict on a display with no window manager")
        sys.exit(0)
    if r["frames"] > 0 or r["loop"] > 2:
        sys.exit("idle-count: K89d FIRED -- an idle daemon with no deadline ran frames or woke: the "
                 "windowless pump is driven by something other than a deadline or a wake")
    sys.exit(0)
if leg == "daemon-timer":
    r = phase("daemon timer", 120, settle=2.0)
    # An interval of N.x periods holds up to N + 1 deadlines (the
    # fencepost): one frame a period is that bound. Two a period -- a
    # `Timers` firing's deadline frame plus its wake -- would read 2N.
    bound = r["fperiods"] + 1
    print(f"idle-count [daemon timer]: K89d -- frames {r['frames']} for {r['fperiods']} periods "
          f"(bounds {r['fperiods'] // 2}..{bound}: one windowless frame a period, and the fencepost; "
          f"under half is a timer that is not running)")
    if r["frames"] > bound:
        sys.exit("idle-count: K89d FIRED -- the daemon ran more than one windowless frame a period")
    # And a floor (M91/T91.52, R-scripts-gates-7): a daemon whose timer
    # never ran drew 0 frames, which the bound above accepts.
    if r["frames"] < r["fperiods"] // 2:
        sys.exit(f"idle-count: the daemon's 120 ms timer drew {r['frames']} frames in {r['fperiods']} "
                 f"periods, floor {r['fperiods'] // 2}: it is not running")
    sys.exit(0)
if leg == "lss-still":
    # M91/T91.43 (D10): a window whose `.lss` is read live polls the file
    # every LSS_POLL_MS (250 ms). A poll is ONE wake of the loop thread: the
    # session checks the file's modification time and the window asks for
    # a frame only when it changed. So with nothing saved: about 0 frames,
    # and at most one loop-thread wake a period (4 a second) and the
    # fencepost, plus the two reads' own. The window is fixtures/hot-window
    # built `agent` in the dev profile (live by `debug_assertions`, no
    # `hot` watcher).
    r = phase("lss still", 250, settle=20.0)
    el = r["periods"] * 0.25
    wake_bound = r["periods"] + 1 + 2
    print(f"idle-count [lss still]: loop-thread wakes {r['loop']} = {r['loop'] / el:.2f}/s for {r['periods']} "
          f"periods of 250 ms (bound {wake_bound}: 4/s, the fencepost and the two reads'); "
          f"frames {r['frames']} (bound 2: a still window draws nothing for a poll)")
    if r["loop"] > wake_bound:
        sys.exit("idle-count: D10 FIRED -- a live .lss window woke its loop more than once a poll period: "
                 "a poll is asking for a frame, or something else wakes it")
    if r["frames"] > 2:
        sys.exit("idle-count: a live .lss window drew frames with nothing saved: the poll asks for a frame")
    if r["loop"] < r["periods"] // 2:
        sys.exit("idle-count: a live .lss window woke under half a time a poll period -- is it live, "
                 "and is the poll's deadline reaching the loop?")
    sys.exit(0)
if leg is not None:
    sys.exit(f"idle-count: no leg {leg!r}; have daemon-still, daemon-timer, lss-still")


# A fresh window is not idle: the window manager maps, places and exposes
# it, and on a shared display other windows opening do the same -- the
# first seconds drew hundreds of frames in a probe. So the still phase
# waits 20 s before its first read.
#
# **Both phases are judged** (M91/T91.52, R-scripts-gates-7). Until then
# they printed their counts and asserted nothing, so a window that woke
# for nothing, or a timer that never ran, left `just live` green. Bounds
# from docs/results-frame-cost.md, "Idle", on a display with no window
# manager (Xephyr); on a shared desktop window-system events draw real
# frames, and the still phase fails there and says so.
r = phase("still", settle=20.0)
still_wakes = 2 + int(-(-secs // 30))
print(f"idle-count [still]: frames {r['frames']} (bound 0), loop-thread wakes {r['loop']} "
      f"(bound {still_wakes}: the two reads' own and one a 30 s)")
bad = []
if r["frames"] > 0:
    bad.append(f"a still window drew {r['frames']} frames: something asks for a frame with nothing "
               "scheduled (on a shared desktop, window-system events do: run it on a private display)")
if r["loop"] > still_wakes:
    bad.append(f"a still window woke its loop {r['loop']} times, bound {still_wakes}: it is not "
               "waiting on `Wait` with nothing due")
call("input.click", {"selector": "#toggle-sub"})
r = phase("timer", 120)
lo, hi = r["fperiods"], 2 * (r["fperiods"] + 1)
print(f"idle-count [timer]: frames {r['frames']} for {r['fperiods']} periods "
      f"(bounds {lo}..{hi}: at least one a period, at most two and the fencepost)")
if r["frames"] < lo:
    bad.append(f"the 120 ms timer drew {r['frames']} frames in {r['fperiods']} periods, floor {lo}: "
               "it is not running -- did the toggle land, and does its deadline reach the loop?")
if r["frames"] > hi:
    bad.append(f"the 120 ms timer drew {r['frames']} frames in {r['fperiods']} periods, bound {hi}: "
               "more than a deadline frame and its result's frame each period")
# **The timer, covered** (M92/T92.67, R-g-desk-6): a window another covers
# entirely stops its animation and presents nothing, but its timers still
# fire. The setup is asserted: the window says it was told it is covered.
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "live"))
from xcover import Cover
cover = Cover(int(pid))
cover.on()
time.sleep(1.0)
seen = call("app.presents")
r = phase("timer covered", 120, settle=1.0)
after = call("app.presents")
cover.off()
print(f"idle-count [timer covered]: occlusions {seen.get('occlusions')} (setup: at least 1), visible "
      f"{seen.get('visible')}; frames {r['frames']} for {r['fperiods']} periods (floor {lo}); presents "
      f"{after['presents'] - seen['presents']} (bound 0)")
if not seen.get("occlusions"):
    bad.append("the covered timer leg's window was not told it is covered: the count below proves nothing")
if r["frames"] < r["fperiods"]:
    bad.append(f"covered, the 120 ms timer drew {r['frames']} frames in {r['fperiods']} periods: a hidden "
               "window's timer must keep firing (R-g-desk-6)")
if after["presents"] - seen["presents"] > 0:
    bad.append(f"covered, the window presented {after['presents'] - seen['presents']} frames")
call("input.click", {"selector": "#toggle-sub"})
if bad:
    sys.exit("idle-count: " + "\nidle-count: ".join(bad))
