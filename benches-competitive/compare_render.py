#!/usr/bin/env python3
"""Render one `compare.sh` measurement into docs/results-competitive.md
(M92/T92.1): everything between `<!-- compare:begin -->` and
`<!-- compare:end -->` is replaced, and nothing outside it is touched.

    compare_render.py <measurement.tsv> <doc.md>

The measurement is `kind arm workload n metric run value unit`, one row
per number per run (compare.sh's header says what each kind is). Each
table cell is the **lowest** run with the highest in brackets, so the
spread is beside every figure, and the number of runs is in the table.
A ratio is computed here from the same lowest figures, never typed.

It refuses to write a section with a hole in it: a fulgurite or foreign
row with no value at a size the measurement claims to have run fails by
name. The Lumen arms are the exception, and only when the measurement
recorded their skip.
"""
import re
import sys
from collections import defaultdict

BEGIN = "<!-- compare:begin -->"
END = "<!-- compare:end -->"


def load(path):
    meta, skips = {}, {}
    frame = defaultdict(list)   # (arm, workload, n, metric) -> [values]
    vello = defaultdict(list)   # (arm, label) -> [ms]
    vello_mpx = {}
    apps = {}                   # (kind, arm) -> text
    for line in open(path, encoding="utf-8"):
        f = line.rstrip("\n").split("\t")
        if len(f) < 8:
            continue
        kind, arm, wl, n, metric, _run, value, _unit = f[:8]
        # criterion's id carries the `+`; the arm's name everywhere else does not.
        arm = arm.replace("lumen+semantics", "lumen-semantics")
        if kind == "meta":
            meta[arm] = metric
        elif kind == "skip":
            skips[arm] = metric
        elif kind == "frame":
            try:
                frame[(arm, wl, int(n), metric)].append(float(value))
            except ValueError:
                pass
        elif kind == "vello":
            vello[(arm, metric)].append(float(value))
            vello_mpx[metric] = n
        elif kind == "rss" and metric == "rss_offcard":
            # A GPU arm whose process was not in the driver's list: its
            # figure is software GL's, kept beside the GPU column, never
            # in it (R-g-close-81).
            apps[("rss_offcard", arm)] = (value, _unit)
        elif kind in ("size", "rss"):
            apps[(kind, arm)] = value
    return meta, skips, frame, vello, vello_mpx, apps


def num(v):
    """1234.5 -> '1 234.5', as the document's older tables write it."""
    s = f"{v:,.1f}".replace(",", " ")
    return s


class Table:
    def __init__(self, frame, skips, sizes):
        self.frame, self.skips, self.sizes = frame, skips, sizes

    def values(self, arm, wl, n, pat):
        hit = [v for (a, w, nn, m), vs in self.frame.items()
               if a == arm and w == wl and nn == n and re.fullmatch(pat, m) for v in vs]
        return hit

    def lo(self, arm, wl, n, pat):
        v = self.values(arm, wl, n, pat)
        return min(v) if v else None

    def cell(self, arm, wl, n, pat):
        v = self.values(arm, wl, n, pat)
        if not v:
            if arm in self.skips:
                return "skipped"
            sys.exit(f"compare-render: no value for {arm} / {wl} / {n} rows / {pat}: "
                     f"the measurement has a hole, and a table with one is not written")
        return f"{num(min(v))} ({num(max(v))})"

    def runs(self, arm, wl, pat):
        c = {len(self.values(arm, wl, n, pat)) for n in self.sizes}
        c.discard(0)
        if not c:
            return "0"
        return str(min(c)) if len(c) == 1 else f"{min(c)}-{max(c)}"

    def row(self, label, arm, wl, pat, bold=False):
        cells = [self.cell(arm, wl, n, pat) for n in self.sizes]
        if bold:
            label, cells = f"**{label}**", [f"**{c}**" if c != "skipped" else c for c in cells]
        return f"| {label} | " + " | ".join(cells) + f" | {self.runs(arm, wl, pat)} |"


def render(meta, skips, frame, vello, vello_mpx, apps):
    sizes = sorted({n for (_, _, n, _) in frame})
    t = Table(frame, skips, sizes)
    head = "| arm | " + " | ".join(f"{n:,}".replace(",", " ") for n in sizes) + " | runs |"
    rule = "|---|" + "---:|" * (len(sizes) + 1)
    big = sizes[-1]
    bign = f"{big:,}".replace(",", " ")
    out = []
    w = out.append

    w(BEGIN)
    w("<!-- Written by `just compare` (benches-competitive/compare_render.py) from one")
    w("     measurement. Do not edit between the markers: re-run the recipe. -->")
    w("")
    w(f"**Measured {meta['date']} at `{meta['sha']}`**, by `just compare`. "
      f"{meta.get('cpu', 'unknown CPU')}, governor `{meta.get('governor', 'unknown')}`, "
      f"GTK {meta.get('gtk4', '?')}, Qt {meta.get('qt6', '?')}, display `{meta.get('display', '?')}`. "
      f"One-minute load {meta.get('load_start', '?')} at the start, "
      f"{meta.get('load_after_fulgurite', '?')} after the fulgurite arms and "
      f"{meta.get('load_end', '?')} at the end.")
    w("")
    w(f"Each cell is microseconds: the lowest of the arm's runs, with the highest in "
      f"brackets. fulgurite's arms have {meta.get('runs', '?')} runs, interleaved; every other "
      f"arm has {meta.get('runs_foreign', '?')}. A run is a minimum of 200 iterations (fulgurite, "
      f"GTK, Qt, Slint, GPUI) or criterion's median of 20 samples (iced, masonry, egui, Lumen).")
    w("")

    # --- point ---------------------------------------------------------------
    w("### One row of N changes: the matched stopping point, no raster")
    w("")
    w(head)
    w(rule)
    w(t.row("fulgurite, `Host::pump_with` (what an application runs)", "fulgurite", "point", r"pump \(Host\)", bold=True))
    w(t.row("fulgurite, hand-assembled layout + display list", "fulgurite", "point", r"\+paint"))
    w(t.row("fulgurite, hand-assembled layout", "fulgurite", "point", r"layout"))
    w(t.row("GTK (measure only)", "gtk", "point", r"layout \(measure\)"))
    w(t.row("iced", "iced", "point", r"build_frame/iced/\d+_rows"))
    w(t.row("GPUI (update + `Window::draw`, no present)", "gpui", "point", r"update\+draw \(no present\)"))
    w(t.row("Qt (natural update)", "qt", "point", r"natural update"))
    w(t.row("masonry (Xilem's widget layer)", "masonry", "point", r"frame/masonry/\d+_rows"))
    w(t.row("egui", "egui", "point", r"build_frame/egui/\d+_rows"))
    w(t.row("Lumen (memoized)", "lumen-memoized", "point", r"build_frame/lumen_memoized/\d+_rows"))
    w(t.row("Lumen", "lumen", "point", r"build_frame/lumen/\d+_rows"))
    w(t.row("Lumen + semantics", "lumen-semantics", "point", r"frame/lumen\+semantics/\d+_rows"))
    w("")

    pump = t.lo("fulgurite", "point", big, r"pump \(Host\)")
    hand = t.lo("fulgurite", "point", big, r"\+paint")
    lay = t.lo("fulgurite", "point", big, r"layout")
    w(f"At {bign} rows, each arm's lowest over fulgurite's lowest:")
    w("")
    w("| arm | against `Host::pump_with` | against the hand-assembled loop |")
    w("|---|---:|---:|")
    for label, arm, pat in [
        ("iced", "iced", r"build_frame/iced/\d+_rows"),
        ("GPUI", "gpui", r"update\+draw \(no present\)"),
        ("Qt (natural update)", "qt", r"natural update"),
        ("masonry", "masonry", r"frame/masonry/\d+_rows"),
        ("egui", "egui", r"build_frame/egui/\d+_rows"),
        ("Lumen (memoized)", "lumen-memoized", r"build_frame/lumen_memoized/\d+_rows"),
        ("Lumen", "lumen", r"build_frame/lumen/\d+_rows"),
    ]:
        v = t.lo(arm, "point", big, pat)
        if v is None:
            w(f"| {label} | skipped | skipped |")
        else:
            w(f"| {label} | **{v / pump:.1f}×** | {v / hand:.1f}× |")
    g = t.lo("gtk", "point", big, r"layout \(measure\)")
    w("")
    w(f"GTK's arm measures and never paints, so it belongs against fulgurite's `layout` "
      f"alone: {g / lay:.1f}× at {bign} rows.")
    w(f"`Host::pump_with` is {pump / hand:.2f}× the hand-assembled loop on the same tree.")
    w("")

    # --- churn ---------------------------------------------------------------
    w("### Full frame: every row of N changes")
    w("")
    w(head)
    w(rule)
    w(t.row("fulgurite, `Host::pump_with`", "fulgurite", "churn", r"pump \(Host\)", bold=True))
    w(t.row("fulgurite, hand-assembled layout + display list", "fulgurite", "churn", r"\+paint"))
    w(t.row("fulgurite, hand-assembled layout", "fulgurite", "churn", r"layout"))
    w(t.row("GTK (set + measure)", "gtk-bench5", "churn", r"stage\.set_measure"))
    w(t.row("iced", "iced", "churn", r"churn_frame/iced/\d+_rows"))
    w(t.row("GPUI (update + `Window::draw`)", "gpui", "churn", r"update\+draw"))
    w(t.row("Qt (set + layout)", "qt-bench5", "churn", r"stage\.set_layout"))
    w(t.row("Qt (set + layout + paint)", "qt-bench5", "churn", r"stage\.set_layout_paint"))
    w(t.row("Lumen", "lumen", "churn", r"churn_frame/lumen/\d+_rows"))
    w("")
    cp = t.lo("fulgurite", "churn", big, r"pump \(Host\)")
    ch = t.lo("fulgurite", "churn", big, r"\+paint")
    parts = []
    for label, arm, pat in [("iced", "iced", r"churn_frame/iced/\d+_rows"),
                            ("GPUI", "gpui", r"update\+draw"),
                            ("Qt (set + layout)", "qt-bench5", r"stage\.set_layout"),
                            ("GTK", "gtk-bench5", r"stage\.set_measure"),
                            ("Lumen", "lumen", r"churn_frame/lumen/\d+_rows")]:
        v = t.lo(arm, "churn", big, pat)
        if v is not None:
            parts.append(f"{label} {v / cp:.1f}× ({v / ch:.1f}× the hand-assembled loop)")
    w(f"At {bign} rows against `Host::pump_with`: " + "; ".join(parts) + ".")
    w("")

    # --- the control -------------------------------------------------------------
    # §7's figures, from its tables: the last measurement before this recipe
    # existed. The foreign arms are the control: their versions are pinned, so
    # what they moved by is the machine and the display, not the frameworks.
    if big == 3000:
        w("### The control: the same arms on 2026-09-22")
        w("")
        w("§7's figures beside this run's, at 3 000 rows, one row changing. The foreign "
          "arms' versions are pinned, so their column is what the machine and the display "
          "moved by; fulgurite's is that and 800-odd commits.")
        w("")
        w("| arm | 2026-09-22 (§7) | this run | this run / §7 |")
        w("|---|---:|---:|---:|")
        moved = []
        for label, arm, pat, old, own in [
            ("fulgurite, hand-assembled layout + display list", "fulgurite", r"\+paint", 32.3, True),
            ("fulgurite, hand-assembled layout", "fulgurite", r"layout", 14.5, True),
            ("GTK (measure only)", "gtk", r"layout \(measure\)", 112.2, False),
            ("iced", "iced", r"build_frame/iced/\d+_rows", 290.1, False),
            ("Qt (natural update)", "qt", r"natural update", 304.8, False),
            ("masonry", "masonry", r"frame/masonry/\d+_rows", 896.3, False),
            ("egui", "egui", r"build_frame/egui/\d+_rows", 812.3, False),
            ("Lumen", "lumen", r"build_frame/lumen/\d+_rows", 1447.4, False),
        ]:
            v = t.lo(arm, "point", big, pat)
            if v is None:
                w(f"| {label} | {num(old)} | skipped | — |")
                continue
            w(f"| {label} | {num(old)} | {num(v)} | {v / old:.2f} |")
            if not own:
                moved.append(v / old)
        if moved:
            w("")
            w(f"The foreign arms run at {min(moved):.2f} to {max(moved):.2f} of their §7 figures.")
        w("")

    # --- with raster -----------------------------------------------------------
    w("### One row of N changes, with the changed pixels rasterised")
    w("")
    w("A different stopping point from the tables above, and the only one Slint has.")
    w("")
    w(head)
    w(rule)
    w(t.row("fulgurite, `+render (damage)`", "fulgurite", "point", r"\+render \(damage\)", bold=True))
    w(t.row("fulgurite, `+render (full)`", "fulgurite", "point", r"\+render \(full\)"))
    w(t.row("Qt (natural update + paint)", "qt", "point", r"natural update\+paint"))
    w(t.row("Slint (update + render of the damage)", "slint", "point", r"update\+render \(damage\)"))
    w(t.row("Slint, every row changes (update + render)", "slint", "churn", r"update\+render"))
    w("")
    sd = t.lo("slint", "point", big, r"update\+render \(damage\)")
    fd = t.lo("fulgurite", "point", big, r"\+render \(damage\)")
    qd = t.lo("qt", "point", big, r"natural update\+paint")
    w(f"At {bign} rows against fulgurite's `+render (damage)`: Qt {qd / fd:.1f}×, "
      f"Slint {sd / fd:.1f}×.")
    w("")

    # --- fulgurite's own -------------------------------------------------------
    w("### fulgurite's own rows")
    w("")
    w(head)
    w(rule)
    for label, wl, pat in [
        ("`pump: idle` (`Host::pump_with`, nothing changed)", "point", r"pump: idle"),
        ("`idle (floor)` (the hand-assembled loop, nothing changed)", "point", r"idle \(floor\)"),
    ]:
        w(t.row(label, "fulgurite", wl, pat))
    w(t.row("`+paint` with `observe` compiled in", "fulgurite-observe", "point", r"\+paint"))
    w(t.row("`+paint +observe` (the journal running)", "fulgurite-observe", "point", r"\+paint \+observe"))
    w("")

    # --- vello -----------------------------------------------------------------
    if vello:
        w("### The rasteriser against `vello_cpu`")
        w("")
        w("`vello-cpu-arm --features simd,threads`, 16 vello threads, milliseconds, the "
          "same scene on both sides (`docs/results-vello.md` says what the arm is).")
        w("")
        w("| canvas | Mpx | fulgurite | vello_cpu | vello / fulgurite | runs |")
        w("|---|---:|---:|---:|---:|---:|")
        for label in ["tally window", "720p", "1080p", "1440p", "4K"]:
            a, b = vello.get(("fulgurite", label)), vello.get(("vello_cpu", label))
            if not a or not b:
                sys.exit(f"compare-render: the vello arm has no '{label}' row")
            w(f"| {label} | {vello_mpx[label]} | {min(a):.2f} ({max(a):.2f}) | {min(b):.2f} ({max(b):.2f}) "
              f"| {min(b) / min(a):.2f}× | {len(a)} |")
        w("")

    # --- apps --------------------------------------------------------------------
    w("### Idle RSS and distributable size")
    w("")
    w("| arm | idle RSS | size |")
    w("|---|---:|---|")
    offcard = False
    for label, arm in [("**fulgurite**", "fulgurite-app"), ("fulgurite (lean)", "fulgurite-lean"),
                       ("Qt", "qt-app"), ("Slint", "slint-app"), ("GTK", "gtk-app"),
                       ("iced", "iced-app"), ("Xilem", "xilem-app"), ("GPUI", "gpui-app"),
                       ("Lumen", "lumen-app")]:
        if arm in skips and ("size", arm) not in apps:
            w(f"| {label} | skipped | skipped |")
            continue
        size = apps.get(("size", arm))
        if size is None:
            sys.exit(f"compare-render: no size for {arm}")
        rss = apps.get(("rss", arm), "—")
        if rss == "NOT MEASURED":
            rss = "not measured"
        elif rss == "NOT ON THE CARD":
            mb, on = apps.get(("rss_offcard", arm), ("?", "on-card ?/3"))
            n = on.split()[-1].split("/")[0] if on.startswith("on-card ") else "?"
            rss = f"not on the card ({mb}; listed on {n} of 3 launches)"
            offcard = True
        w(f"| {label} | {rss} | {size} |")
    w("")
    if offcard:
        w("**\"Not on the card\"**: the reference GPU's driver was loaded, but the arm's "
          "process was not in its process list on every launch, so it drew with something "
          "else: another GL (a nested X server gives Mesa's software GL whatever the "
          "card) or the CPU (Qt's widgets on the desktop's X server). The figure beside "
          "it is that renderer's, not the GPU's.")
        w("")
    gpu = meta.get("reference_gpu", "unknown")
    if not gpu.startswith("loaded"):
        w(f"**\"Not measured\" is the reference GPU: {gpu}.** Qt, GTK, Slint, iced, Xilem, "
          "GPUI and Lumen render through GL or wgpu, and Qt loads its GL integration at start, so "
          "their resident size is the driver's as much as their own. A software adapter's "
          "figure is not recorded in the GPU's place. fulgurite's software canvas draws on "
          "the CPU and is measured.")
        w("")

    if skips:
        w("### Skipped, by name")
        w("")
        for arm, why in sorted(skips.items()):
            w(f"- `{arm}`: {why}")
        w("")
    w(END)
    return "\n".join(out) + "\n"


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    tsv, doc = sys.argv[1], sys.argv[2]
    block = render(*load(tsv))
    text = open(doc, encoding="utf-8").read()
    if text.count(BEGIN) != 1 or text.count(END) != 1 or text.index(BEGIN) > text.index(END):
        sys.exit(f"compare-render: {doc} must hold exactly one {BEGIN} ... {END} pair")
    a, b = text.index(BEGIN), text.index(END) + len(END) + 1
    open(doc, "w", encoding="utf-8").write(text[:a] + block + text[b:])
    print(f"compare-render: wrote {len(block.splitlines())} lines between the markers of {doc}")


if __name__ == "__main__":
    main()
