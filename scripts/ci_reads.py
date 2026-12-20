#!/usr/bin/env python3
"""Record which files and directories each `just ci` step opens
(M103/T103.0, docs/plan-ci-time-m103.md).

    ci_reads.py ROOT OUTDIR

watches every directory under ROOT except `target/` and `.git/` (and every
directory created there while it runs) with inotify, and attributes each
`open` to the step `scripts/ci.sh --measure` says is running. ci.sh writes a
step's name, or `.end`, to OUTDIR/ctl and waits for a line on OUTDIR/ack.
Before acknowledging, the recorder drains every event already queued, so a
read made by a step that has exited lands on that step and not the next.

Per step it writes OUTDIR/<step>.reads, one line per path, sorted (a step
named again adds to its file):
    f <path>    a file the step opened (exec included)
    d <path>    a directory the step opened (listed)
and `! overflow` first if the kernel's event queue overflowed during the
step, which makes that step's set incomplete.

What it cannot see is the plan's T103.0 note: inotify reports `open`, not
`stat`, so a warm cargo build (fingerprints compare times, they open
nothing) and an existence check record nothing. It is a measurement, not a
gate, and nothing reads its output as a key yet.
"""
import ctypes
import os
import select
import struct
import sys

IN_OPEN = 0x20
IN_CREATE = 0x100
IN_MOVED_TO = 0x80
IN_Q_OVERFLOW = 0x4000
IN_IGNORED = 0x8000
IN_ISDIR = 0x40000000
IN_NONBLOCK = 0o4000
IN_CLOEXEC = 0o2000000
MASK = IN_OPEN | IN_CREATE | IN_MOVED_TO

libc = ctypes.CDLL("libc.so.6", use_errno=True)
libc.inotify_add_watch.argtypes = [ctypes.c_int, ctypes.c_char_p, ctypes.c_uint32]

root = os.path.realpath(sys.argv[1])
out = sys.argv[2]
os.makedirs(out, exist_ok=True)

fd = libc.inotify_init1(IN_NONBLOCK | IN_CLOEXEC)
if fd < 0:
    sys.exit(f"ci_reads: inotify_init1 failed: {os.strerror(ctypes.get_errno())}")

wds = {}  # wd -> path relative to root ("" for root)
# Directories this process opened itself (os.walk, adding a watch): the
# parent's watch reports each as an open, and it is not the step's.
own = {}


def skipped(rel):
    top = rel.split("/", 1)[0]
    return top in ("target", ".git")


def watch_tree(rel):
    for dirpath, dirnames, _ in os.walk(os.path.join(root, rel) if rel else root):
        r = os.path.relpath(dirpath, root)
        r = "" if r == "." else r
        if r and skipped(r):
            dirnames[:] = []
            continue
        if r:
            own[r] = own.get(r, 0) + 1
        wd = libc.inotify_add_watch(fd, os.fsencode(dirpath), MASK)
        if wd >= 0:
            wds[wd] = r
        dirnames[:] = [d for d in dirnames if not skipped(os.path.join(r, d) if r else d)]


watch_tree("")

ctl_path = os.path.join(out, "ctl")
ack_path = os.path.join(out, "ack")
for p in (ctl_path, ack_path):
    if not os.path.exists(p):
        os.mkfifo(p)
# O_RDWR on a FIFO does not block on Linux and never sees EOF.
ctl = os.open(ctl_path, os.O_RDWR | os.O_NONBLOCK)

step = None
reads = set()
overflow = False
HDR = struct.calcsize("iIII")


def drain():
    global overflow
    while True:
        try:
            buf = os.read(fd, 1 << 20)
        except BlockingIOError:
            return
        i = 0
        while i < len(buf):
            wd, mask, _cookie, ln = struct.unpack_from("iIII", buf, i)
            name = buf[i + HDR:i + HDR + ln].rstrip(b"\0").decode("utf-8", "surrogateescape")
            i += HDR + ln
            if mask & IN_Q_OVERFLOW:
                overflow = True
                continue
            if mask & IN_IGNORED:
                wds.pop(wd, None)
                continue
            base = wds.get(wd)
            if base is None:
                continue
            rel = f"{base}/{name}" if base and name else (name or base)
            if mask & (IN_CREATE | IN_MOVED_TO):
                if mask & IN_ISDIR and not skipped(rel):
                    watch_tree(rel)
                continue
            if mask & IN_ISDIR and own.get(rel):
                own[rel] -= 1
                continue
            if step is not None and rel:
                reads.add(("d " if mask & IN_ISDIR else "f ") + rel)
            elif step is not None and mask & IN_ISDIR:
                reads.add("d .")


def flush():
    global reads, overflow
    if step is None:
        return
    # A step named again resumes (the selftest runner steps aside for a
    # reset inside a plant, M103/T103.11): its reads are the union.
    path = os.path.join(out, f"{step}.reads")
    if os.path.exists(path):
        for line in open(path).read().splitlines():
            if line == "! overflow":
                overflow = True
            elif line:
                reads.add(line)
    with open(path, "w") as f:
        if overflow:
            f.write("! overflow\n")
        for r in sorted(reads):
            f.write(r + "\n")
    reads = set()
    overflow = False


pending = b""
while True:
    ready, _, _ = select.select([fd, ctl], [], [])
    if fd in ready:
        drain()
    if ctl in ready:
        try:
            pending += os.read(ctl, 4096)
        except BlockingIOError:
            pass
        while b"\n" in pending:
            line, pending = pending.split(b"\n", 1)
            name = line.decode().strip()
            drain()
            flush()
            step = None if name == ".end" else name
            with open(ack_path, "w") as a:
                a.write("ok\n")
            if name == ".end":
                sys.exit(0)
