#!/usr/bin/env python3
"""The one launcher every live script uses — M42/T42.2
(`docs/plan-drive-identity.md` §2.3).

A live gate is only evidence about the process it drove, so this names
that process and refuses any other. Until M42 each script launched its
own window: a leftover window holding the port answered for a build
that had failed to bind, and both "strategy" legs of `just widget-drive`
drove that one stranger and printed `0 failed` (R18-F1). The strategy a
leg reported was a label the script set for itself.

In order, for one leg:

1. **A display**, or exit 77 — M43 §2's skip code. What 77 means to an
   aggregate is M43's policy; this is only where the code lives.
2. **A port**: `--port`, else `FULGURITE_LIVE_PORT`, else a free one —
   from `FULGURITE_LIVE_PORT_RANGE` (`7880-7899`) when set, from the kernel
   otherwise — and **a port that already answers is refused** before
   anything is launched: `port already answering on 127.0.0.1:P (owner
   pid Q)`.
3. **The binary itself**, not `cargo run` (whose pid is cargo's), with
   `FULGURITE_AGENT_ADDR` set (M48/T48.11 settled on the one name, R13-F10),
   and its log at `target/live/<script>-<leg>.log` — per
   worktree, per leg, so two worktrees or two legs never share one.
   Its windows are asked onto the monitor the user is not reading, without
   focus — `scripts/drive_window.sh`'s defaults, filled in here when the
   script did not source it.
4. **Waits for the port while its own child is alive**, and prints the
   log's tail if the child dies first: `child exited 3: agent: cannot
   bind ...` (M42/T42.1 made a failed bind exit 3).
5. **Identity, twice, independently.** The kernel's answer — the
   listening socket's owner, from `ss -ltnpH`, or `/proc/net/tcp` inode
   matching when `ss` shows no owner — must be the launched pid. Then the
   process's own answer — `app.diagnostics`' `process` block
   (`AgentHost::process_info`) — must name the same pid, the leg's
   declared strategy and exactly the leg's declared features among the
   ones that change what a drive can observe (`shadow-oracle`,
   `reload`; the strategy is its own check since M55/T55.4). **And
   `test-hooks`, of every leg** (M92/T92.25): the launcher places each
   window through the window crate's test hooks, so a build without them
   is refused here (and refuses itself, naming the variable it was
   handed). `--shipping` is the one exception: a leg that measures a
   build as a consumer ships it, launched with none of the six set. `--identity socket` skips the second, for
   binaries that predate it (T42.8's re-run of old commits).
   It prints: `drove pid P (socket owner P), strategy S, features F, exe E`.
   Then **where its windows opened**: each must sit on the monitor
   `FULGURITE_WINDOW_POS` names, or the leg fails (`check_placement` says
   when it cannot look).
   A child that dies between binding and answering is reported as step 4's
   death, with its status and log tail (M83/T83.7).
6. **The drive**, with `{port}`, `{addr}`, `{pid}`, `{log}` substituted in
   its argv and `FULGURITE_AGENT_ADDR`, `FULGURITE_LIVE_PORT`, `FULGURITE_LIVE_PID`,
   `FULGURITE_LIVE_STRATEGY` (the process's, not the script's),
   `FULGURITE_LIVE_FEATURES` and `FULGURITE_LIVE_EXPECT_FEATURES` in its
   environment.
7. **Stop** (M42/T42.3, R18-F9): the child must still be alive — one
   that died mid-drive fails the leg with its status — and its log must
   hold exactly `--expect-panics` lines containing `panicked at` (0 unless
   the leg provokes panics on purpose); it prints `app log: N panics`.
   **Only then** is it stopped: killed, or with `--stop quit` asked to
   quit over `app.quit` and required to **exit 0** — a panic on the way
   out is visible only in that status, which is why the log is read
   first. **Every window with an endpoint quits** (M48/T48.13, R13-F9:
   until then only counter-window had `app.quit`): the default `--stop`
   is `quit` with an agent and `kill` without; the exit is timed against
   a 2 s bound and the port must stop listening, and the log scan above
   stays as the second check.

Exit status: the drive's when it failed, 1 for a refusal of the
launcher's own, 77 for no display, 0 otherwise.

Without an agent (`--no-agent`: `gpu_parity`, `wake_gate`) steps 2, 4
and 5 are skipped; `--settle S` waits S seconds, checking the child is
alive, instead of waiting for a port.

`--min-run S` (M91, R-l-35) is for an app that is expected to exit by
itself after doing something that takes time: it must have run at least S
seconds from launch to exit, and the time is printed beside the floor.
Exit status 0 alone cannot tell "ran to its own end" from "returned at
once", which is what a windowless program does when its loop exits early.
"""
from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import signal
import socket
import subprocess
import sys
import threading
import time
from pathlib import Path

# How long a quit window may take to exit before it is a hang
# (docs/results-load-independence.md).
QUIT_HANG_S = 60

ROOT = Path(__file__).resolve().parent.parent.parent
#: The features a leg declares, because they change what a drive can
#: observe: `shadow-oracle` decides whether `app.shadow` can say
#: anything, `reload` whether `app.failure` can. **Not the strategy**
#: since M55/T55.4: it was the `everything` feature, and is now the
#: session's type parameter, checked by `--expect-strategy` alone.
#: `shaping` since M81/T81.4: whether the build can lay text out
#: `Shaping::Complex` at all, which decides what a right-to-left label's
#: `ui.regionHash` can be (`docs/plan-shaped-paint.md`).
#: `test-hooks` since M92/T92.25: the window crate's, and whether the six
#: variables below are read at all. Expected of every leg but a
#: `--shipping` one, so no leg has to name it.
TRACKED = ("shadow-oracle", "reload", "shaping", "test-hooks")
NAMES = {"shadow-oracle": "the shadow oracle", "reload": "panic recovery (reload)",
         "shaping": "shaped text (shaping)",
         "test-hooks": "the window's test hooks (the window crate's `test-hooks`, which its "
                       "`agent` turns on)"}
#: The six test hooks (`crates/fulgurite-winit/src/hooks.rs`, `VARS`). A
#: build without `test-hooks` refuses to start with one of them set.
HOOKS = ("FULGURITE_SHOT", "FULGURITE_PROFILE", "FULGURITE_PROFILE_CLICK",
         "FULGURITE_WINDOW_POS", "FULGURITE_WINDOW_INACTIVE", "FULGURITE_SCALE")


def say(tag: str, msg: str) -> None:
    print(f"{tag}: {msg}", flush=True)


def fail(tag: str, msg: str, code: int = 1):
    print(f"{tag}: FAIL -- {msg}", file=sys.stderr, flush=True)
    raise SystemExit(code)


def has_display() -> bool:
    return bool(os.environ.get("DISPLAY") or os.environ.get("WAYLAND_DISPLAY"))


# -- who owns a port ---------------------------------------------------------

def answering(port: int) -> bool:
    try:
        with socket.create_connection(("127.0.0.1", port), timeout=0.5):
            return True
    except OSError:
        return False


def _owners_ss(port: int) -> list[int]:
    try:
        out = subprocess.run(["ss", "-ltnpH", f"sport = :{port}"],
                             capture_output=True, text=True, timeout=5).stdout
    except (OSError, subprocess.TimeoutExpired):
        return []
    return sorted({int(p) for p in re.findall(r"pid=(\d+),", out)})


def _owners_proc(port: int) -> list[int]:
    """The fallback §5 names: listening inodes from /proc/net/tcp{,6},
    matched against every /proc/<pid>/fd we may read."""
    inodes = set()
    for table in ("/proc/net/tcp", "/proc/net/tcp6"):
        try:
            lines = open(table).read().splitlines()[1:]
        except OSError:
            continue
        for ln in lines:
            f = ln.split()
            if len(f) > 9 and f[3] == "0A" and int(f[1].rsplit(":", 1)[1], 16) == port:
                inodes.add(f[9])
    pids = set()
    for d in Path("/proc").iterdir():
        if not d.name.isdigit():
            continue
        try:
            for fd in (d / "fd").iterdir():
                link = os.readlink(fd)
                if link.startswith("socket:[") and link[8:-1] in inodes:
                    pids.add(int(d.name))
        except OSError:
            continue
    return sorted(pids)


def owners(port: int) -> tuple[list[int], str]:
    o = _owners_ss(port)
    if o:
        return o, "ss"
    return _owners_proc(port), "/proc"


def free_port() -> int:
    rng = os.environ.get("FULGURITE_LIVE_PORT_RANGE")
    if rng:
        lo, hi = (int(x) for x in rng.split("-"))
        for p in range(lo, hi + 1):
            if answering(p) or owners(p)[0]:
                continue
            try:
                with socket.socket() as s:
                    s.bind(("127.0.0.1", p))
                return p
            except OSError:
                continue
        raise SystemExit(f"launch: no free port in FULGURITE_LIVE_PORT_RANGE={rng}")
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


# -- the agent ----------------------------------------------------------------

def rpc(port: int, method: str, params: dict | None = None, timeout: float = 15.0) -> dict:
    with socket.create_connection(("127.0.0.1", port), timeout=timeout) as s:
        f = s.makefile("rwb")
        f.write((json.dumps({"jsonrpc": "2.0", "id": 1, "method": method,
                             "params": params or {}}) + "\n").encode())
        f.flush()
        line = f.readline()
    if not line:
        raise RuntimeError(f"{method}: the connection closed without a reply")
    r = json.loads(line)
    if "error" in r:
        raise RuntimeError(f"{method}: {r['error']}")
    return r["result"]


def log_tail(log: Path, n: int = 15) -> str:
    try:
        lines = log.read_text(errors="replace").splitlines()
    except OSError:
        return "(no log)"
    return "\n".join("    | " + ln for ln in lines[-n:])


def last_line(log: Path) -> str:
    try:
        lines = [ln for ln in log.read_text(errors="replace").splitlines() if ln.strip()]
    except OSError:
        return ""
    return lines[-1] if lines else ""


def placement(env: dict) -> None:
    """Fill in `scripts/drive_window.sh`'s window placement for a script
    that did not source it: the first monitor xrandr does not mark
    primary, and no focus. Whatever the environment already says wins,
    as it does in the helper, which stays the one place the rule lives."""
    if "FULGURITE_WINDOW_POS" in env and "FULGURITE_WINDOW_INACTIVE" in env:
        return
    r = subprocess.run(["bash", "-c", '. "$1" && printf "%s\\n%s\\n" "${FULGURITE_WINDOW_POS-}" '
                        '"$FULGURITE_WINDOW_INACTIVE"', "_", str(ROOT / "scripts" / "drive_window.sh")],
                       env=env, capture_output=True, text=True)
    pos, _, inactive = r.stdout.partition("\n")
    if pos:
        env.setdefault("FULGURITE_WINDOW_POS", pos)
    env.setdefault("FULGURITE_WINDOW_INACTIVE", inactive.strip() or "1")


def monitors(env: dict) -> list[tuple[str, int, int, int, int]]:
    """`xrandr --listmonitors` as (name, x, y, w, h)."""
    try:
        out = subprocess.run(["xrandr", "--listmonitors"], env=env, capture_output=True,
                             text=True, timeout=5).stdout
    except (OSError, subprocess.TimeoutExpired):
        return []
    got = []
    for line in out.splitlines()[1:]:
        m = re.search(r"(\d+)/\d+x(\d+)/\d+\+(-?\d+)\+(-?\d+)\s+(\S+)\s*$", line)
        if m:
            w, h, x, y = map(int, m.groups()[:4])
            got.append((m.group(5), x, y, w, h))
    return got


def windows_of(pid: int, env: dict) -> list[tuple[str, int, int, int, int]]:
    """The child's top-level windows as (id, x, y, w, h). The pid comes
    from `wmctrl -lp` (`_NET_WM_PID`); the position from `xwininfo`,
    because `wmctrl -G` is off by a monitor's width under Muffin."""
    try:
        ls = subprocess.run(["wmctrl", "-lp"], env=env, capture_output=True, text=True,
                            timeout=5)
    except (OSError, subprocess.TimeoutExpired):
        return []
    got = []
    for line in ls.stdout.splitlines():
        f = line.split()
        if len(f) < 3 or f[2] != str(pid):
            continue
        info = subprocess.run(["xwininfo", "-id", f[0]], env=env, capture_output=True,
                              text=True).stdout
        num = dict(re.findall(r"(Absolute upper-left X|Absolute upper-left Y|Width|Height):"
                              r"\s+(-?\d+)", info))
        if len(num) == 4:
            got.append((f[0], int(num["Absolute upper-left X"]),
                        int(num["Absolute upper-left Y"]), int(num["Width"]), int(num["Height"])))
    return got


def check_placement(tag: str, pid: int, env: dict) -> None:
    """**Every window a leg opens is on the monitor `FULGURITE_WINDOW_POS`
    names** -- the secondary one, by `placement`'s default -- and not in
    front of what the user is reading. A window manager may refuse the
    request, so this looks: the centre of each of the child's windows
    must lie inside that monitor, or the leg fails, as does no position
    at all with a second monitor there. Not checked, and said so, with
    no position asked for (one monitor), no `wmctrl`/`xwininfo`
    or no EWMH window manager (Xvfb, a bare Xephyr), or no window."""
    pos = env.get("FULGURITE_WINDOW_POS", "")
    m = re.fullmatch(r"\s*(-?\d+)\s*,\s*(-?\d+)\s*", pos)
    if "FULGURITE_WINDOW_POS" not in env and len(monitors(env)) > 1:
        # `placement` sets it whenever there is a monitor to move to; an
        # empty value is a script's own choice (motion_present's Xephyr).
        fail(tag, "FULGURITE_WINDOW_POS is unset with more than one monitor -- the window "
                  "opens wherever the window manager likes, maybe in front of the user "
                  "(a `--shipping` leg cannot be placed: run it under a nested server)")
    if not m:
        say(tag, "placement: no position asked for, not checked")
        return
    px, py = map(int, m.groups())
    mon = next(((n, x, y, w, h) for n, x, y, w, h in monitors(env)
                if x <= px < x + w and y <= py < y + h), None)
    if mon is None:
        say(tag, f"placement: {pos} is on no monitor xrandr lists, not checked")
        return
    if not shutil.which("wmctrl") or not shutil.which("xwininfo") or \
            subprocess.run(["wmctrl", "-m"], env=env, capture_output=True).returncode != 0:
        say(tag, "placement: no wmctrl, xwininfo or EWMH window manager, not checked")
        return
    wins, deadline = [], time.time() + 3
    while not wins and time.time() < deadline:
        wins = windows_of(pid, env)
        if not wins:
            time.sleep(0.1)
    if not wins:
        say(tag, f"placement: pid {pid} has no window, not checked")
        return
    n, x0, y0, w0, h0 = mon
    off = [(i, x, y) for i, x, y, w, h in wins
           if not (x0 <= x + w // 2 < x0 + w0 and y0 <= y + h // 2 < y0 + h0)]
    if off:
        fail(tag, f"window {off[0][0]} opened at ({off[0][1]}, {off[0][2]}), off monitor {n} "
                  f"({w0}x{h0}+{x0}+{y0}) that FULGURITE_WINDOW_POS={pos} asked for")
    say(tag, f"placement: {len(wins)} window(s) on {n} at "
             + ", ".join(f"({x}, {y})" for _, x, y, _, _ in wins))


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--script", required=True, help="the live script's name, for messages and the log path")
    ap.add_argument("--leg", default="only")
    ap.add_argument("--display-only", action="store_true",
                    help="only step 1: exit 77 without a display, 0 with one")
    ap.add_argument("--exe")
    ap.add_argument("--arg", action="append", default=[], help="an argument for the binary; `--arg=--flag` for one that starts with a dash")
    ap.add_argument("--env", action="append", default=[], help="K=V for the binary's environment")
    ap.add_argument("--port", type=int)
    ap.add_argument("--no-agent", action="store_true")
    ap.add_argument("--settle", type=float, default=0.0)
    ap.add_argument("--timeout", type=float, default=60.0, help="seconds to wait for the port")
    ap.add_argument("--identity", choices=("full", "socket"), default="full")
    ap.add_argument("--expect-strategy",
                    help="what the process must report, by its last path segment with or without "
                         "its parameters: `Everything`, `Boundaries` or `Boundaries<256>`")
    ap.add_argument("--expect-features", default="",
                    help=f"comma-separated, among {', '.join(TRACKED)}: exactly these, no others")
    ap.add_argument("--shipping", action="store_true",
                    help="the binary is built as a consumer ships it, without the window crate's "
                         "`test-hooks`: none of the six hook variables is set for it (so its "
                         "window is not placed), and one passed with --env is refused. Needs "
                         "--no-agent: an agent build has the hooks")
    ap.add_argument("--stop", choices=("kill", "quit", "wait"), default=None,
                    help="kill: check the app is alive and its log clean, then kill it; "
                         "quit: the same checks, then `app.quit` and its exit status must be 0; "
                         "wait: the app is the test, and runs to its own exit within --timeout. "
                         "Default: quit with an agent, kill without (M48/T48.13)")
    ap.add_argument("--expect-exit",
                    help="the app must exit by itself after the drive: an integer, or `nonzero`")
    ap.add_argument("--min-run", type=float, default=None,
                    help="with --stop wait or --expect-exit: the app must have run at least this "
                         "many seconds before it exited by itself")
    ap.add_argument("--expect-panics", default="0",
                    help="how many `panicked at` lines the log must hold -- the panics this leg "
                         "provokes on purpose. Exact, so one more is still a failure; `N-M` for a "
                         "leg whose provoked panic the app may repeat (M89/T89.7: a hot build refused "
                         "for a panicking boot is booted again when the watcher builds it again)")
    ap.add_argument("drive", nargs=argparse.REMAINDER)
    a = ap.parse_args()
    if a.min_run is not None and not (a.stop == "wait" or a.expect_exit):
        ap.error("--min-run needs --stop wait or --expect-exit: only an app that exits by itself has a run time")
    if a.stop is None:
        # Every window with an endpoint quits over `app.quit` and must exit
        # 0 within 2 s (M48/T48.13, §2.5 of plan-drive-identity.md).
        a.stop = "kill" if a.no_agent else "quit"
    tag = f"{a.script} [{a.leg}]"

    # 1. a display
    if not has_display():
        say(a.script, "no display -- skipped (77)")
        return 77
    if a.display_only:
        return 0
    if not a.exe:
        fail(tag, "--exe is required")
    drive = a.drive[1:] if a.drive[:1] == ["--"] else a.drive
    expect = {f for f in a.expect_features.split(",") if f}
    unknown = expect - set(TRACKED)
    if unknown:
        fail(tag, f"--expect-features names {sorted(unknown)}, not among {TRACKED}")
    if a.shipping and not a.no_agent:
        fail(tag, "--shipping needs --no-agent: a build that serves the endpoint has the test hooks")
    if a.shipping and "test-hooks" in expect:
        fail(tag, "--shipping and --expect-features test-hooks contradict each other")
    if not a.shipping:
        # M92/T92.25: every other leg's window is placed through the hooks.
        expect.add("test-hooks")

    env = dict(os.environ)
    env.setdefault("RUST_BACKTRACE", "1")
    for kv in a.env:
        k, _, v = kv.partition("=")
        if a.shipping and k in HOOKS:
            fail(tag, f"--shipping with --env {k}: a build without `test-hooks` refuses to start "
                      f"with it set")
        env[k] = v
    if a.shipping:
        for k in HOOKS:
            env.pop(k, None)
    else:
        placement(env)

    # 2. a port nobody else answers on
    port = None
    if not a.no_agent:
        port = a.port or int(os.environ.get("FULGURITE_LIVE_PORT") or 0) or free_port()
        if answering(port):
            o, how = owners(port)
            fail(tag, f"port already answering on 127.0.0.1:{port} "
                      f"(owner pid {', '.join(map(str, o)) or '?'}, by {how}) -- refusing to "
                      f"launch into it: whatever answers is not the build this leg names")
        addr = f"127.0.0.1:{port}"
        env["FULGURITE_AGENT_ADDR"] = addr

    # 3. the binary itself, its log per script and leg
    logdir = ROOT / "target" / "live"
    logdir.mkdir(parents=True, exist_ok=True)
    safe_leg = re.sub(r"[^A-Za-z0-9_.-]", "_", a.leg)
    log = logdir / f"{a.script}-{safe_leg}.log"
    logf = open(log, "wb")
    child = subprocess.Popen([a.exe, *a.arg], env=env, stdout=logf, stderr=subprocess.STDOUT,
                             stdin=subprocess.DEVNULL, start_new_session=True)
    # When the child really exited, for --min-run: noted by a waiter thread
    # at the exit itself. The launcher's own steps take seconds (the
    # placement check alone waits up to 3 for a window), so "now, when the
    # launcher got round to looking" credits an app that returned at once
    # with a run of 3 s.
    launched_at = time.monotonic()
    exited_at = []

    def note_exit():
        child.wait()
        exited_at.append(time.monotonic())

    # Only for a leg that asks: every other leg waits on the child as before.
    waiter = threading.Thread(target=note_exit, daemon=True)
    if a.min_run is not None:
        waiter.start()
    say(tag, f"launched {a.exe} as pid {child.pid}"
             + (f" on 127.0.0.1:{port}" if port else "") + f", log {log.relative_to(ROOT)}")

    def stop() -> int | None:
        """Kill what is still running. The verdict on how it ended is
        the caller's."""
        if child.poll() is None:
            try:
                os.killpg(child.pid, signal.SIGTERM)
            except ProcessLookupError:
                pass
            try:
                child.wait(timeout=5)
            except subprocess.TimeoutExpired:
                os.killpg(child.pid, signal.SIGKILL)
                child.wait()
        logf.close()
        return child.returncode

    try:
        # 4. wait for the port, while the child lives
        if port:
            deadline = time.time() + a.timeout
            while not answering(port):
                if child.poll() is not None:
                    print(log_tail(log), file=sys.stderr)
                    fail(tag, f"child exited {child.returncode}: {last_line(log)}")
                if time.time() > deadline:
                    print(log_tail(log), file=sys.stderr)
                    fail(tag, f"127.0.0.1:{port} did not come up within {a.timeout:.0f} s")
                time.sleep(0.1)
        elif a.settle:
            deadline = time.time() + a.settle
            while time.time() < deadline:
                if child.poll() is not None:
                    print(log_tail(log), file=sys.stderr)
                    fail(tag, f"child exited {child.returncode} while settling: {last_line(log)}")
                time.sleep(0.1)

        # 5. identity: the kernel's answer, then the process's
        strategy, features = "?", []
        if port:
            o, how = owners(port)
            if o != [child.pid]:
                fail(tag, f"socket owner {', '.join(map(str, o)) or '(none visible)'} is not the "
                          f"launched pid {child.pid} (by {how})")
            if a.identity == "full":
                try:
                    p = rpc(port, "app.diagnostics").get("process") or {}
                except (OSError, RuntimeError) as e:
                    # A child that dies between binding its port and
                    # answering (M83/T83.7: a shader refusal that panicked
                    # in wgpu's handler) is reported as a death, with its
                    # status and log, not as a closed connection.
                    try:
                        child.wait(timeout=2)
                    except subprocess.TimeoutExpired:
                        pass
                    if child.poll() is not None:
                        print(log_tail(log), file=sys.stderr)
                        fail(tag, f"child exited {child.returncode} before answering app.diagnostics: "
                                  f"{last_line(log)}")
                    fail(tag, f"app.diagnostics was not answered: {e}")
                if p.get("supported") is not True:
                    fail(tag, f"the process cannot say which it is: app.diagnostics.process = {p!r}")
                if p.get("pid") != child.pid:
                    fail(tag, f"diagnostics pid {p.get('pid')} is not the launched pid {child.pid}")
                strategy = p.get("strategy", "?")
                features = list(p.get("features") or [])
                short = strategy.rsplit("::", 1)[-1]
                if a.expect_strategy and a.expect_strategy not in (short, short.split("<")[0]):
                    fail(tag, f"expected {a.expect_strategy}, got {strategy}")
                have = {f for f in features if f in TRACKED}
                for f in sorted(expect - have):
                    fail(tag, f"expected {NAMES[f]} in this build (feature `{f}`); "
                              f"the process reports features {features}")
                for f in sorted(have - expect):
                    fail(tag, f"{NAMES[f]} present in a leg that does not expect it (feature "
                              f"`{f}`); the process reports features {features}")
                say(tag, f"drove pid {child.pid} (socket owner {o[0]}), strategy {strategy}, "
                         f"features {','.join(features) or '-'}, exe {p.get('exe')}")
            else:
                say(tag, f"drove pid {child.pid} (socket owner {o[0]}, by {how}), "
                         f"identity: socket only")
        check_placement(tag, child.pid, env)
        env["FULGURITE_LIVE_PID"] = str(child.pid)
        env["FULGURITE_LIVE_STRATEGY"] = strategy
        env["FULGURITE_LIVE_FEATURES"] = ",".join(features)
        env["FULGURITE_LIVE_EXPECT_FEATURES"] = ",".join(sorted(expect))
        env["FULGURITE_LIVE_LOG"] = str(log)
        # The binary this leg launched (M102/T102.13): a drive that renders a
        # reference with "the same build" must run this one, since a leg's
        # binary is a copy under target/leg-bins and the shared cargo output
        # holds whichever leg was built last.
        env["FULGURITE_LIVE_EXE"] = str(Path(a.exe).resolve())
        if port:
            env["FULGURITE_LIVE_PORT"] = str(port)

        # 6. the drive
        rc = 0
        if drive:
            subst = {"{port}": str(port or ""), "{addr}": f"127.0.0.1:{port}" if port else "",
                     "{pid}": str(child.pid), "{log}": str(log)}
            argv = []
            for x in drive:
                for k, v in subst.items():
                    x = x.replace(k, v)
                argv.append(x)
            rc = subprocess.call(argv, env=env, cwd=ROOT)
            if rc:
                say(tag, f"the drive exited {rc}; the app's log ends:")
                print(log_tail(log, 30), flush=True)

        # 7. stop -- liveness and the log first, then the app's own exit
        # (M42/T42.3, R18-F9). A panic after the drive's last assertion is
        # still a panic, and a kill hides the app's exit status.
        verdict = []
        if a.stop in ("kill", "quit") and not a.expect_exit and child.poll() is not None:
            verdict.append(f"the app died during the drive: child exited {child.returncode}: "
                           f"{last_line(log)}")
        if a.expect_exit and child.poll() is None:
            try:
                child.wait(timeout=5)
            except subprocess.TimeoutExpired:
                pass
        logf.flush()
        text = log.read_text(errors="replace")
        panics = [ln for ln in text.splitlines() if "panicked at" in ln]
        lo, _, hi = a.expect_panics.partition("-")
        lo = int(lo)
        hi = int(hi) if hi else lo
        # A count inside the range is the count allowed; outside it, the
        # range's floor is named.
        allowed = len(panics) if lo <= len(panics) <= hi else lo
        if a.expect_exit == "nonzero" or (a.expect_exit and a.expect_exit not in ("0",)):
            allowed = max(allowed, len(panics))  # this leg exists to die
        say(tag, f"app log: {len(panics)} panic{'s' if len(panics) != 1 else ''} "
                 f"(expected {allowed})")
        if len(panics) != allowed:
            verdict.append(f"app log: {len(panics)} panic{'s' if len(panics) != 1 else ''}, "
                           f"expected {allowed}; first: {panics[0] if panics else '-'}")
        quit_at = None
        if a.stop == "quit" and child.poll() is None:
            try:
                rpc(port, "app.quit")
                quit_at = time.time()
            except (OSError, RuntimeError, ValueError) as e:
                verdict.append(f"app.quit was not answered: {e}")
        if a.stop in ("quit", "wait") or a.expect_exit:
            # 60 s after a quit: a hang ceiling. It was 10 s, with a 2 s
            # bound on the exit below, which load can cross on a correct
            # exit (docs/results-load-independence.md).
            try:
                child.wait(timeout=a.timeout if a.stop == "wait" else QUIT_HANG_S)
            except subprocess.TimeoutExpired:
                stop()
                verdict.append("the app was expected to exit and was still running after "
                               f"{a.timeout if a.stop == 'wait' else QUIT_HANG_S:.0f} s")
            code = child.returncode
            if a.min_run is not None and code is not None:
                waiter.join(timeout=2)
                ran = (exited_at[0] if exited_at else time.monotonic()) - launched_at
                say(tag, f"ran {ran:.2f} s before exiting by itself (floor {a.min_run:.2f} s)")
                if ran < a.min_run:
                    verdict.append(f"the app exited after {ran:.2f} s, under its {a.min_run:.2f} s floor -- "
                                   "it did not run to its own end")
            if quit_at is not None and code is not None:
                ms = (time.time() - quit_at) * 1000
                still = answering(port)
                # Printed, not judged: that it exited at all is the claim,
                # and the wait above has a ceiling.
                say(tag, f"app.quit: exited in {ms:.0f} ms (ceiling {QUIT_HANG_S} s); port still listening: {still}")
                if still:
                    verdict.append(f"app.quit: port {port} still answers after the app exited")
            want = a.expect_exit or "0"
            ok = code != 0 if want == "nonzero" else code == int(want)
            if a.stop == "wait":
                # The app is the test: its own output is the report.
                print(log_tail(log, 40), flush=True)
            say(tag, f"app exit status: {code} (expected {want})")
            if not ok:
                verdict.append(f"app exited {code}, expected {want}")
        stop()
        if verdict:
            print(log_tail(log), file=sys.stderr)
            for v in verdict[:-1]:
                print(f"{tag}: FAIL -- {v}", file=sys.stderr)
            fail(tag, verdict[-1])
        return rc
    except SystemExit:
        stop()
        raise
    except BaseException:
        stop()
        raise


if __name__ == "__main__":
    raise SystemExit(main())
