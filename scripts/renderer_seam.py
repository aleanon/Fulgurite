#!/usr/bin/env python3
"""A window drawn by a program's own renderer -- M92/T92.46 (R-g-trait-12,
docs/plan-goal-fixes-d06e7bec.md).

    renderer_seam.py EXE COUNT
    renderer_seam.py --selftest

Run as scripts/renderer_seam.sh's drive (FULGURITE_AGENT_ADDR set by
scripts/live/launch.py). EXE is fixtures/renderer-seam's binary, whose
program names a renderer of its own (`Program::renderer_with`); the
window was opened at COUNT.

What it holds, each with its quantity printed beside its bound:

1. THE SETUP. The window says its backend is the software presenter over
   "the program's renderer" (`app.presents`), and its `#value` reads
   COUNT. Without the first, every comparison below would be of the
   framework's canvas with itself.
2. THE FIRST FRAME is the frame the same renderer draws headless
   (`EXE --shot`): 0 bytes differ. The control, the headless frame at
   COUNT + 1, must differ.
3. A CLICK IS A PARTIAL REDRAW, AND RIGHT. After `#inc` is clicked the
   window's damage (`ui.lastDamage`) is under half the window, and the
   frame the renderer then holds equals the one it holds after
   `app.repaintAll`: 0 bytes differ. So the damage, the page and the text
   painter reached the renderer through the window as one scene, and it
   needed nothing else to keep its frame right.

Exit 0 on a pass, 1 on a failure or a broken setup, 77 when the window is
not at scale 1 (the headless frame is).
"""
from __future__ import annotations

import base64
import io
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, __file__.rsplit("/", 1)[0])
from agent_client import AgentClient  # noqa: E402

try:
    from PIL import Image
except ImportError:  # pragma: no cover
    sys.exit("renderer_seam needs Pillow: pip install pillow")

WANT_BACKEND = "the program's renderer"


def headless(exe: str, count: int) -> tuple[int, int, bytes]:
    """`EXE --shot` at `count`, with no display in its environment."""
    env = {k: v for k, v in os.environ.items() if k not in ("DISPLAY", "WAYLAND_DISPLAY", "FULGURITE_AGENT_ADDR")}
    with tempfile.TemporaryDirectory() as d:
        path = Path(d) / "shot.ppm"
        subprocess.run([exe, "--shot", str(path), str(count)], env=env, check=True, capture_output=True, timeout=60)
        data = path.read_bytes()
    m = re.match(rb"P6\s+(\d+)\s+(\d+)\s+(\d+)\s", data)
    if not m:
        raise RuntimeError(f"--shot wrote no P6 image ({data[:16]!r})")
    w, h = int(m.group(1)), int(m.group(2))
    body = data[m.end():]
    if len(body) != w * h * 3:
        raise RuntimeError(f"--shot: {len(body)} bytes for {w}x{h}")
    return w, h, body


def differing(a: bytes, b: bytes) -> int:
    if len(a) != len(b):
        return max(len(a), len(b))
    return sum(1 for x, y in zip(a, b) if x != y)


def judge(backend, value, count, first, control, damaged, window, partial) -> list[str]:
    """Every failure, by name; empty is a pass. Pure, so `--selftest` can
    hand it canned figures."""
    bad = []
    if WANT_BACKEND not in str(backend):
        bad.append(f"setup: the window's backend is {backend!r}, not one over {WANT_BACKEND!r}")
    if str(value) != f"clicked {count} times":
        bad.append(f"setup: the window's #value reads {value!r}, not the count it was opened at ({count})")
    if control == 0:
        bad.append("the control frame is identical: the first-frame comparison cannot fail")
    if first != 0:
        bad.append(f"the window's first frame differs from the renderer's headless one by {first} bytes (bound 0)")
    if not 0 < damaged < window / 2:
        bad.append(f"a click damaged {damaged} px of {window}: not a partial redraw (bound: above 0, under half)")
    if partial != 0:
        bad.append(f"the frame after a partial redraw differs from a full repaint by {partial} bytes (bound 0)")
    return bad


def selftest() -> int:
    ok = dict(backend="software (softbuffer), the program's renderer", value="clicked 3 times", count=3,
              first=0, control=40, damaged=5000, window=51200, partial=0)
    cases = [
        ("a pass", {}, None),
        ("the framework's canvas", {"backend": "software (softbuffer)"}, "setup: the window's backend"),
        ("another count", {"value": "clicked 0 times"}, "setup: the window's #value"),
        ("a first frame that differs", {"first": 12}, "first frame differs"),
        ("a control that cannot fail", {"control": 0}, "control frame is identical"),
        ("a whole-window redraw", {"damaged": 51200}, "not a partial redraw"),
        ("no damage at all", {"damaged": 0}, "not a partial redraw"),
        ("a stale partial frame", {"partial": 6}, "differs from a full repaint"),
    ]
    rc = 0
    for name, change, want in cases:
        bad = judge(**{**ok, **change})
        got = "; ".join(bad) or "pass"
        fine = (want is None and not bad) or (want is not None and any(want in b for b in bad))
        print(f"renderer-seam selftest: {name} -> {got} ({'as wanted' if fine else 'WRONG'})")
        rc |= 0 if fine else 1
    print("renderer-seam selftest: ok" if rc == 0 else "renderer-seam selftest: FAIL")
    return rc


def frame(c: AgentClient) -> tuple[tuple[int, int], bytes, float]:
    shot = c.rpc("ui.screenshot")
    img = Image.open(io.BytesIO(base64.b64decode(shot["image_base64"]))).convert("RGB")
    return img.size, img.tobytes(), float(shot.get("scale", 1.0))


def main(argv: list[str]) -> int:
    if len(argv) == 2 and argv[1] == "--selftest":
        return selftest()
    if len(argv) != 3:
        print(__doc__)
        return 2
    exe, count = argv[1], int(argv[2])
    c = AgentClient()
    c.rpc("ui.waitSettled")
    backend = c.rpc("app.presents").get("backend")
    value = c.rpc("ui.resolve", selector="#value").get("value")
    size, live, scale = frame(c)
    if scale != 1.0:
        print(f"renderer-seam: skip -- the window is at scale {scale}; the headless frame is at 1")
        return 77
    w, h, want = headless(exe, count)
    if size != (w, h):
        print(f"renderer-seam: FAIL -- setup: the window's frame is {size[0]}x{size[1]}, the headless one {w}x{h}")
        return 1
    first = differing(live, want)
    control = differing(live, headless(exe, count + 1)[2])
    print(
        f"renderer-seam: backend {backend!r}; #value {value!r}; first frame {w}x{h} against `{exe} --shot` at "
        f"{count}: {first} bytes differ (bound 0); control, the headless frame at {count + 1}: {control} bytes "
        f"differ (must be above 0)"
    )

    since = c.rpc("ui.lastDamage").get("frame")
    c.click("#inc")
    c.rpc("ui.waitSettled")
    after = c.rpc("ui.resolve", selector="#value").get("value")
    if after != f"clicked {count + 1} times":
        print(f"renderer-seam: FAIL -- setup: the click did not land: #value reads {after!r}")
        return 1
    dmg = c.rpc("ui.lastDamage", since=since)
    if dmg.get("truncated"):
        print("renderer-seam: FAIL -- setup: the journal no longer reaches the frame before the click")
        return 1
    _, partial_frame, _ = frame(c)
    c.rpc("app.repaintAll")
    c.rpc("ui.waitSettled")
    _, full_frame, _ = frame(c)
    partial = differing(partial_frame, full_frame)
    moved = differing(partial_frame, live)
    # The journal's regions, logical, which at scale 1 are the window's pixels.
    damaged = int(sum(max(0.0, r[2] - r[0]) * max(0.0, r[3] - r[1]) for r in dmg.get("regions") or []))
    print(
        f"renderer-seam: a click on #inc: {damaged} px damaged of {w * h} ({damaged * 100.0 / (w * h):.1f}%, bound: "
        f"under 50%); the frame differs from the one before by {moved} bytes; after `app.repaintAll` it differs by "
        f"{partial} bytes (bound 0)"
    )
    if moved == 0:
        print("renderer-seam: FAIL -- setup: the click changed no pixel of the renderer's frame")
        return 1
    bad = judge(backend, value, count, first, control, damaged, w * h, partial)
    for b in bad:
        print(f"renderer-seam: FAIL -- {b}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
