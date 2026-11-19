#!/usr/bin/env python3
"""The live window's canvas against a headless render of the same state --
M92/T92.24 (R-g-desk-12, docs/plan-goal-fixes-d06e7bec.md).

    canvas_parity.py EXE COUNT

Run as part of a live leg's drive (FULGURITE_AGENT_ADDR set by
scripts/live/launch.py), BEFORE anything clicks: the window is the tally
at COUNT with no pointer over it and nothing focused, which is the frame
`FULGURITE_SHOT=out.ppm EXE COUNT` renders with no display at all.

WHY. `ui_check.py presented` reads the window's surface back and compares
it with the canvas: the one check that sees the blit and the present.
softbuffer can read a surface back on X11 and nowhere else, so on a
Wayland window that check cannot be made, and the Wayland leg ran with
no check of its pixels at all. This is the nearest one that can be made
there: every byte of the canvas the Wayland build drew, on a compositor,
equals the frame the same binary draws headless.

WHAT IT DOES NOT SEE. The copy into the compositor's buffer and the
commit. A build that draws the right canvas and presents nothing passes
here; `presented` is what catches that, and it does not exist on Wayland.

Three things are asserted about the setup before anything is compared,
because a comparison of two frames in which nothing happened agrees:
the window's `#value` reads COUNT; the window is at scale 1 (the headless
render is); and the two frames have one size. Then the control: the same
comparison against a headless render at COUNT + 1 must DIFFER, and by how
many bytes is printed beside the bound, so a comparison that cannot fail
is visible in the output.

Exit 0 on a match, 1 on a difference or a broken setup, 77 when the
window is not at scale 1 (a skip, which `just live` refuses unless
allowed).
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
    sys.exit("canvas_parity needs Pillow: pip install pillow")


def fnv_rgba(rgb: bytes) -> str:
    """The agent's `ui.regionHash` (FNV-1a over RGBA) from RGB bytes; the
    canvas is opaque, so alpha is 255 throughout."""
    h = 0xCBF29CE484222325
    for k in range(0, len(rgb), 3):
        for b in (rgb[k], rgb[k + 1], rgb[k + 2], 255):
            h = ((h ^ b) * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return f"{h:016x}"


def headless(exe: str, count: int) -> tuple[int, int, bytes]:
    """`FULGURITE_SHOT` of EXE at `count`, with no display in its
    environment: width, height and RGB bytes."""
    env = {k: v for k, v in os.environ.items() if k not in ("DISPLAY", "WAYLAND_DISPLAY", "FULGURITE_AGENT_ADDR")}
    with tempfile.TemporaryDirectory() as d:
        path = Path(d) / "shot.ppm"
        env["FULGURITE_SHOT"] = str(path)
        subprocess.run([exe, str(count)], env=env, check=True, capture_output=True, timeout=60)
        data = path.read_bytes()
    m = re.match(rb"P6\s+(\d+)\s+(\d+)\s+(\d+)\s", data)
    if not m:
        raise RuntimeError(f"FULGURITE_SHOT wrote no P6 image ({data[:16]!r})")
    w, h = int(m.group(1)), int(m.group(2))
    body = data[m.end():]
    if len(body) != w * h * 3:
        raise RuntimeError(f"FULGURITE_SHOT: {len(body)} bytes for {w}x{h}")
    return w, h, body


def differing(a: bytes, b: bytes) -> int:
    if len(a) != len(b):
        return max(len(a), len(b))
    return sum(1 for x, y in zip(a, b) if x != y)


def main(argv: list[str]) -> int:
    if len(argv) != 3:
        print(__doc__)
        return 2
    exe, count = argv[1], int(argv[2])
    c = AgentClient()
    # A frame has been drawn and nothing is pending.
    c.rpc("ui.waitSettled")
    value = str(c.rpc("ui.resolve", selector="#value").get("value"))
    if value != str(count):
        print(f"canvas-parity: FAIL -- setup: the window's #value reads {value!r}, the headless render is at {count}")
        return 1
    shot = c.rpc("ui.screenshot")
    scale = float(shot.get("scale", 1.0))
    if scale != 1.0:
        print(f"canvas-parity: skip -- the window is at scale {scale}; the headless render is at 1")
        return 77
    live_img = Image.open(io.BytesIO(base64.b64decode(shot["image_base64"]))).convert("RGB")
    live = live_img.tobytes()
    w, h, want = headless(exe, count)
    if live_img.size != (w, h):
        print(f"canvas-parity: FAIL -- setup: the window's canvas is {live_img.size[0]}x{live_img.size[1]}, the headless frame {w}x{h}")
        return 1
    # Both ways of reading the window: the screenshot's bytes, and the
    # hash the agent computes over the frame it holds.
    reply = c.rpc("ui.regionHash", rect=[0.0, 0.0, float(w), float(h)])
    live_hash, want_hash = reply.get("hash"), fnv_rgba(want)
    diff = differing(live, want)
    # The control: the next count is another frame.
    _, _, other = headless(exe, count + 1)
    control = differing(live, other)
    where = "wayland" if os.environ.get("WAYLAND_DISPLAY") and not os.environ.get("DISPLAY") else "x11"
    print(
        f"canvas-parity [{where}]: live canvas {w}x{h} ({reply.get('pixels')} px hashed) against "
        f"`FULGURITE_SHOT` of {exe} at count {count}: {diff} bytes differ (bound 0), "
        f"hash {live_hash} / {want_hash}; control, the headless frame at count {count + 1}: "
        f"{control} bytes differ (must be above 0)"
    )
    if control == 0:
        print("canvas-parity: FAIL -- the control frame is identical: this comparison cannot fail")
        return 1
    if diff != 0 or live_hash != want_hash:
        print("canvas-parity: FAIL -- the window drew another frame than the headless path")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
