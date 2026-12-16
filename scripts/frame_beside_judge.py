#!/usr/bin/env python3
"""Judge the frame arm beside a baseline by the timing rule -- M101/T101.12.

Reads the samples scripts/frame_beside.sh writes (side, build, rows, row,
run, microseconds; one line per figure) and applies the rule
docs/results-consumers.md states ("The timing rule"): each judged row's
median within the baseline's median plus 10%, and its p90 (nearest rank)
within the baseline's plus 25%. **`+paint +observe`** (`agent` builds
only) has its own: plus 30% and plus 35%, the owner's ruling of
2026-12-16 accepting M102/T102.3's per-row audit (it was plus 15% and
plus 25% from the rulings of 2026-12-13 and 2026-12-14). The maximum is
printed, never judged.

Judged: the rows T100.41 judged (docs/results-competitive.md §8), at
1 000 and 3 000 rows. The 100-row figures are printed, not judged: the arm
prints 0.1 us steps, one of which is 3 to 6% of a 100-row stage.

Exit 0 when every judged row holds, 1 naming each that does not, 2 on
bad input. `--selftest` judges canned samples both ways.
"""
import math
import sys
from collections import defaultdict

# (build, row) -> median ceiling as a fraction over the baseline
JUDGED = {
    ("plain", "pump (Host)"): 0.10,
    ("plain", "layout"): 0.10,
    ("plain", "+paint"): 0.10,
    ("plain", "+render (damage)"): 0.10,
    ("plain", "ALL rows: pump (Host)"): 0.10,
    ("observe", "+paint +observe"): 0.30,
}
P90 = 0.25
# (build, row) -> a p90 ceiling of its own, where one was ruled
P90_OF = {
    ("observe", "+paint +observe"): 0.35,
}
JUDGED_ROWS = (1000, 3000)


def median(x):
    x = sorted(x)
    k = len(x)
    return x[k // 2] if k % 2 else (x[k // 2 - 1] + x[k // 2]) / 2


def p90(x):
    x = sorted(x)
    return x[math.ceil(0.9 * len(x)) - 1]


def judge(lines, out=print):
    d = defaultdict(list)
    for l in lines:
        l = l.rstrip("\n")
        if not l:
            continue
        f = l.split("\t")
        if len(f) != 6:
            raise ValueError(f"bad sample line: {l!r}")
        side, build, n, row, _run, v = f
        d[(build, int(n), row, side)].append(float(v))
    failures = []
    seen = 0
    for (build, row), ceil in JUDGED.items():
        for n in (100,) + JUDGED_ROWS:
            b, h = d.get((build, n, row, "base")), d.get((build, n, row, "head"))
            if not b or not h:
                if n in JUDGED_ROWS:
                    failures.append(f"{row} ({build}) at {n} rows: no samples")
                continue
            if n in JUDGED_ROWS and len(b) != len(h):
                failures.append(f"{row} ({build}) at {n} rows: {len(b)} base samples, {len(h)} head")
            mb, mh, pb, ph = median(b), median(h), p90(b), p90(h)
            dm, dp = mh / mb - 1, ph / pb - 1
            judged = n in JUDGED_ROWS
            pceil = P90_OF.get((build, row), P90)
            ok_m, ok_p = dm <= ceil + 1e-9, dp <= pceil + 1e-9
            verdict = ("holds" if ok_m and ok_p else "OVER") if judged else "not judged"
            out(f"  {row:<22} {build:<7} {n:>5} rows: median {mb:9.2f} -> {mh:9.2f} {dm:+6.1%} "
                f"(ceiling {ceil:+.0%}), p90 {pb:9.2f} -> {ph:9.2f} {dp:+6.1%} (ceiling {pceil:+.0%}), "
                f"max {max(h):.2f} (not judged), {len(h)} runs: {verdict}")
            if judged:
                seen += 1
                if not ok_m:
                    failures.append(f"{row} ({build}) at {n} rows: median {dm:+.1%} over its {ceil:+.0%}")
                if not ok_p:
                    failures.append(f"{row} ({build}) at {n} rows: p90 {dp:+.1%} over its {pceil:+.0%}")
    out(f"frame-beside: {seen} judged rows, {len(failures)} over their ceilings")
    for f in failures:
        out(f"frame-beside: OVER: {f}")
    return failures


def canned(head_scale_render):
    """Eight runs a side of every judged row; head's `+render (damage)` scaled."""
    lines = []
    for run in range(1, 9):
        for n in (100, 1000, 3000):
            for (build, row) in JUDGED:
                base = n / 10 + run * 0.01
                for side in ("base", "head"):
                    v = base * (1.05 if side == "head" else 1.0)
                    if side == "head" and row == "+render (damage)":
                        v = base * head_scale_render
                    lines.append(f"{side}\t{build}\t{n}\t{row}\t{run}\t{v:.2f}")
    return lines


def selftest():
    quiet = lambda *_: None
    ok = judge(canned(1.08), quiet)
    bad = judge(canned(1.12), quiet)
    print(f"frame-beside selftest: +8% render: {len(ok)} over (want 0); +12% render: {len(bad)} over (want 2: 1 000 and 3 000 rows)")
    return 0 if (not ok and len(bad) == 2 and all("+render (damage)" in f for f in bad)) else 1


if __name__ == "__main__":
    if sys.argv[1:] == ["--selftest"]:
        sys.exit(selftest())
    if len(sys.argv) != 2:
        print("usage: frame_beside_judge.py <samples.tsv> | --selftest", file=sys.stderr)
        sys.exit(2)
    try:
        fails = judge(open(sys.argv[1]))
    except (OSError, ValueError) as e:
        print(f"frame-beside: {e}", file=sys.stderr)
        sys.exit(2)
    sys.exit(1 if fails else 0)
