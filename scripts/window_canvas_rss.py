#!/usr/bin/env python3
"""What a software window's retained canvas costs in resident memory --
M92/T92.47 (R-g-raster-3, R-g-mem-7). A record, not a gate:
`just window-canvas-rss`, whose figures are in docs/results-frame-cost.md
("The window's second framebuffer").

    window_canvas_rss.py <pid> <width> <height>

Run as a drive of `scripts/live/launch.py` on a software window. It reads
`/proc/<pid>/smaps` as the window opened, resizes the window to
<width> x <height> with python-xlib, waits for the frame, and reads again.

Two terms grow with the window, and smaps tells them apart without a
prototype:

- **private memory** (the heap and anonymous mappings): the canvas, a
  `Vec<u8>` of `4 * w * h` bytes, and whatever else a larger frame needs;
- **shared memory**: the surface's buffers, which are softbuffer's (a
  POSIX segment named for it on X11).

The canvas cannot be read as one mapping: glibc raises its mmap threshold
to the size of the last mapping it freed, so whether a canvas is a mapping
of its own or part of the heap depends on what the process freed before.
So the private term is read as a difference between the two sizes, and
printed beside the canvas's own growth, `4 * (w * h - w0 * h0)`, where
`w0 x h0` is the size the window opened at: the canvas of that size is
freed when the larger one is made.

**The setup is asserted.** The surface's segment must be resident for at
least one frame of the size asked for, or the window did not resize or is
not on the software backend; and private memory must have grown by at
least nine tenths of the canvas's growth, or the canvas is not where this
looks.
"""
import sys
import time


def read(pid):
    """(VmRSS, private resident, surface resident, surface mappings), bytes."""
    private = surface = n = 0
    cur = None
    with open(f"/proc/{pid}/smaps") as f:
        for line in f:
            head = line.split()
            if "-" in head[0] and len(head) >= 5 and not head[0].endswith(":"):
                cur = (head[1][3] == "s", " ".join(head[5:]))
            elif head[0] == "Rss:" and cur is not None:
                rss = int(head[1]) * 1024
                shared, name = cur
                if shared and "softbuffer" in name:
                    surface += rss
                    n += 1
                elif not shared and (name == "" or name == "[heap]"):
                    private += rss
    with open(f"/proc/{pid}/status") as f:
        total = next(int(line.split()[1]) * 1024 for line in f if line.startswith("VmRSS:"))
    return total, private, surface, n


def resize(pid, w, h):
    from Xlib import X, display

    d = display.Display()
    atom = d.intern_atom("_NET_WM_PID")
    found = []

    def walk(win):
        try:
            p = win.get_full_property(atom, X.AnyPropertyType)
            if p is not None and p.value[0] == pid and win.get_attributes().map_state == X.IsViewable:
                found.append(win)
            for c in win.query_tree().children:
                walk(c)
        except Exception:
            pass

    walk(d.screen().root)
    if not found:
        raise SystemExit(f"window-canvas-rss: FAIL -- no mapped window of pid {pid}")
    g = found[0].get_geometry()
    found[0].configure(width=w, height=h)
    d.sync()
    return g.width, g.height


def mib(b):
    return f"{b / 1048576:.2f} MiB"


def main():
    pid, w, h = (int(a) for a in sys.argv[1:4])
    canvas = 4 * w * h
    t0, p0, s0, _ = read(pid)
    print(f"window-canvas-rss: as opened: VmRSS {mib(t0)} (private {mib(p0)}, surface {mib(s0)})")
    w0, h0 = resize(pid, w, h)
    time.sleep(2.0)
    t1, p1, s1, n = read(pid)
    print(
        f"window-canvas-rss: at {w} x {h}: VmRSS {mib(t1)} (private {mib(p1)}, surface {mib(s1)} in {n} segment(s)); "
        f"one frame of 4 B a pixel is {mib(canvas)}"
    )
    if s1 < canvas:
        raise SystemExit(
            f"window-canvas-rss: FAIL -- the surface's segments hold {s1} B resident, under one {w} x {h} frame "
            f"({canvas} B): the window did not resize, or it is not on the software backend"
        )
    grew = p1 - p0
    growth = canvas - 4 * w0 * h0
    if grew < growth * 9 // 10:
        raise SystemExit(
            f"window-canvas-rss: FAIL -- private memory grew by {grew} B, under nine tenths of the canvas's "
            f"growth from {w0} x {h0} ({growth} B): the canvas is not where this looks"
        )
    print(
        f"window-canvas-rss: private memory grew by {mib(grew)} against the canvas's {mib(growth)} "
        f"from {w0} x {h0} ({grew / (w * h - w0 * h0):.2f} B a new pixel); the surface by {mib(s1 - s0)} ({(s1 - s0) / (w * h - w0 * h0):.2f} B a new pixel); "
        f"the canvas is {100 * canvas / t1:.0f}% of the window's {mib(t1)}, which would be {mib(t1 - canvas)} without it"
    )


if __name__ == "__main__":
    main()
