#!/usr/bin/env python3
"""Compare a GPU window with a software one, by row and by column, against
a measured baseline -- `scripts/gpu_parity.sh`'s comparison (M91/T91.63,
R-wgpu-4).

Until T91.63 each leg was held to 1% of its window over 8 levels: 512 px
on `minimal`'s 320x160, whose measured baseline is 0, and 8,512 px on the
showcase's 1120x760, more than all the ink PaintBox (6,134 px) and
VectorText (1,528 px) draw. A GPU that drew every rounded rect one row low
passed all three legs (198, 1,705 and 1,576 px). A one-row shift is a
*row* of disagreement, so this counts pixels over 8 per row and per
column as well as in total, and bounds each at `2 x b + 2` over the leg's
measured baseline `b` -- `crates/fulgurite-wgpu/tests/parity.rs`'s rule
since M51: twice, so a baseline that doubles is still green; plus two, so
a baseline of 0 is not a bound of 0.

    gpu_compare.py LEG GPU.xwd SOFTWARE.xwd   exit 1 and say why on a fail
    gpu_compare.py --selftest                  both directions, synthetic
"""
import struct
import sys

# Per leg: (total, worst row, worst column), pixels over 8 levels, measured
# on the reference machine (RTX 4070, Vulkan) under Xephyr :73,
# 2026-10-15, two runs alike (`docs/results-gpu.md` §2c).
BASELINES = {
    "minimal": (0, 0, 0),
    "paintbox": (0, 0, 0),
    "vectortext": (0, 0, 0),
}
SOFT = 8


def bound(b):
    return 2 * b + 2


def load(path):
    d = open(path, "rb").read()
    h = struct.unpack(">25I", d[:100])
    hdr, w, ht, bpp, bpl, ncolors = h[0], h[4], h[5], h[11], h[12], h[19]
    px, step = d[hdr + ncolors * 12:], bpp // 8
    return w, ht, [
        (px[y * bpl + x * step + 2], px[y * bpl + x * step + 1], px[y * bpl + x * step])
        for y in range(ht) for x in range(w)
    ]


def compare(a, b, w, h):
    """(total over SOFT, per-row counts, per-column counts, worst delta)."""
    rows, cols, worst = [0] * h, [0] * w, 0
    for i, (pa, pb) in enumerate(zip(a, b)):
        d = max(abs(x - y) for x, y in zip(pa, pb))
        worst = max(worst, d)
        if d > SOFT:
            rows[i // w] += 1
            cols[i % w] += 1
    return sum(rows), rows, cols, worst


def check(leg, a, b, w, h):
    """(ok, report line, failure or None)."""
    if len(a) != len(b):
        return False, f"gpu-parity: {leg}: the two windows are different sizes", "sizes differ"
    total, rows, cols, worst = compare(a, b, w, h)
    wr = max(range(h), key=lambda y: rows[y]) if h else 0
    wc = max(range(w), key=lambda x: cols[x]) if w else 0
    bt, br, bc = BASELINES[leg]
    line = (
        f"gpu-parity: {leg} {w}x{h}, worst channel delta {worst}; px over {SOFT}: "
        f"total {total} (bound {bound(bt)}, baseline {bt}), "
        f"worst row y={wr} {rows[wr] if h else 0} (bound {bound(br)}, baseline {br}), "
        f"worst column x={wc} {cols[wc] if w else 0} (bound {bound(bc)}, baseline {bc})"
    )
    fails = []
    if total > bound(bt):
        fails.append(f"{total} px over {SOFT} in all (bound {bound(bt)})")
    if h and rows[wr] > bound(br):
        fails.append(f"row {wr} differs on {rows[wr]} px (bound {bound(br)}): a shape a row off")
    if w and cols[wc] > bound(bc):
        fails.append(f"column {wc} differs on {cols[wc]} px (bound {bound(bc)}): a shape a column off")
    if fails:
        return False, line, f"gpu-parity: the {leg} backends disagree: " + "; ".join(fails)
    return True, line, None


def selftest():
    """Synthetic 320x160 windows: a page, a 100x40 bar and a 30x60 bar."""
    w, h = 320, 160
    page, ink = (250, 250, 250), (40, 90, 200)

    def frame(dx=0, dy=0, noise=()):
        f = [page] * (w * h)
        for (x0, y0, x1, y1) in ((20, 40, 120, 80), (200, 30, 230, 90)):
            for y in range(y0 + dy, y1 + dy):
                for x in range(x0 + dx, x1 + dx):
                    f[y * w + x] = ink
        for (x, y) in noise:
            f[y * w + x] = (0, 0, 0)
        return f

    good = frame()
    cases = [
        ("identical", frame(), True),
        ("two stray pixels, at the bound", frame(noise=((5, 5), (300, 150))), True),
        ("every shape one row low", frame(dy=1), False),
        ("every shape one column right", frame(dx=1), False),
        ("three stray pixels in one row", frame(noise=((5, 5), (6, 5), (7, 5))), False),
    ]
    fail = 0
    for name, other, want in cases:
        ok, line, why = check("minimal", other, good, w, h)
        print(f"gpu-compare selftest: {name}: {'ok' if ok else 'refused'} (want {'ok' if want else 'refused'})"
              f"{'' if ok else ' -- ' + why}")
        if ok != want:
            fail = 1
    print("gpu-compare selftest: ok" if not fail else "gpu-compare selftest: FAIL")
    return fail


def main(argv):
    if argv[1:] == ["--selftest"]:
        return selftest()
    if len(argv) != 4 or argv[1] not in BASELINES:
        sys.exit(f"usage: {argv[0]} {{{','.join(BASELINES)}}} GPU.xwd SOFTWARE.xwd | --selftest")
    w, h, a = load(argv[2])
    _, _, b = load(argv[3])
    ok, line, why = check(argv[1], a, b, w, h)
    print(line)
    if not ok:
        sys.exit(why)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
