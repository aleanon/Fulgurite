#!/usr/bin/env python3
"""Replay a measured `just ci` against past commits: what would a cache
keyed on recorded reads have re-run? (M103/T103.1, T103.14,
docs/plan-ci-time-m103.md)

    ci_replay.py LOGS WT [N] [--steps] [--cargo-wide] [--at=REV]

LOGS is a `just ci --measure` run's log directory (`steps.tsv`,
`reads/<step>.reads`, `reads-selftest/<tier>/`), WT the CI worktree it ran
in (its `target/selftest/logs/<tier>/times.tsv` holds each unit's seconds).
N first-parent commits before the measured one (REV, default the logs
directory's name) are replayed (default 200).

A step re-runs when a commit changes a file it read, or adds or removes
one in a directory it listed. With per-unit reads (T103.14) a selftest
tier is its units instead: a baseline or plant re-runs on the same rule
over its own reads, plus the runner (`scripts/selftest/run.sh`,
`lib.sh`) and, for a plant, its plant file, which are read outside the
copy; the tier's remainder (the copy's sync, its resets) is paid when any
unit re-runs. `--steps` ignores the per-unit reads (T103.1's figure).

The figure is an upper bound on what a cache skips: inotify sees opens, not
`stat`, and a warm cargo build opens no source it does not recompile, so a
real key (dep-info added) can only be larger. It is a measurement; nothing
judges it but K103.1, read by a person.

`--cargo-wide` bounds it from the other side: every step or unit whose reads
name a `.rs` file or a cargo manifest is keyed on every tracked file of the
workspace's Rust trees (`crates/`, `examples/`, `fixtures/`, `benches*/`,
`tools/`, `experiments/`, the root manifests and toolchain file), which no
real key can exceed. The two runs bracket what a cache with dep-info would
re-run.
"""
import os
import subprocess
import sys

args = [a for a in sys.argv[1:] if not a.startswith("--")]
steps_only = "--steps" in sys.argv
cargo_wide = "--cargo-wide" in sys.argv
logs, wt = args[0], args[1]
n = int(args[2]) if len(args) > 2 else 200
at = next((a[5:] for a in sys.argv[1:] if a.startswith("--at=")), os.path.basename(os.path.normpath(logs)))


def load(path):
    files, dirs = set(), set()
    for line in open(path).read().splitlines():
        if line.startswith("f "):
            files.add(line[2:])
        elif line.startswith("d "):
            dirs.add(os.path.normpath(line[2:]))
    return files, dirs


RUST_TREES = ("crates/", "examples/", "fixtures/", "benches/", "benches-competitive/", "tools/", "experiments/")
RUST_ROOT = {"Cargo.toml", "Cargo.lock", "rust-toolchain.toml"}
wide = set()
if cargo_wide:
    tracked = subprocess.run(["git", "ls-files", "-z"], capture_output=True, text=True, check=True).stdout.split("\0")
    wide = {f for f in tracked if f.startswith(RUST_TREES) or f in RUST_ROOT or f.startswith(".cargo/")}


def widen(files):
    if wide and any(f.endswith(".rs") or os.path.basename(f) in ("Cargo.toml", "Cargo.lock") for f in files):
        return files | wide
    return files


secs = {}
for line in open(os.path.join(logs, "steps.tsv")):
    p = line.rstrip("\n").split("\t")
    if len(p) >= 4 and p[3].isdigit():
        secs[p[0]] = int(p[3])

R = os.path.join(logs, "reads")
steps = {f[:-6]: load(os.path.join(R, f)) for f in os.listdir(R) if f.endswith(".reads")}
steps = {s: (widen(f), d) for s, (f, d) in steps.items() if s in secs}
total = sum(secs.values())

# Per-unit tiers: step name -> [(unit, seconds, files, dirs)], remainder.
tiers = {}
RS = os.path.join(logs, "reads-selftest")
STEP_OF = {"static": "selftest", "build": "selftest-build", "slow": "selftest-slow"}
if not steps_only and os.path.isdir(RS):
    for tier in sorted(os.listdir(RS)):
        step = STEP_OF.get(tier)
        if step not in secs:
            continue
        times = {}
        tpath = os.path.join(wt, "target/selftest/logs", tier, "times.tsv")
        for line in open(tpath):
            kind, what, t = line.rstrip("\n").split("\t")
            times[(kind, what)] = float(t)
        units = []
        for line in open(os.path.join(RS, tier, "units.tsv")):
            unit, what = line.rstrip("\n").split("\t", 1)
            kind = "baseline" if unit.startswith("baseline-") else "plant"
            files, dirs = load(os.path.join(RS, tier, unit + ".reads"))
            files |= {"scripts/selftest/run.sh", "scripts/selftest/lib.sh"}
            if kind == "plant":
                files.add(f"scripts/selftest/plants/{tier}/{unit[len('plant-'):]}.sh")
            units.append((unit, times[(kind, what)], widen(files), dirs))
        rest = max(0.0, secs[step] - sum(u[1] for u in units))
        tiers[step] = (units, rest)

revs = subprocess.run(["git", "rev-list", "--first-parent", "-n", str(n + 1), at],
                      capture_output=True, text=True, check=True).stdout.split()[1:]


def hit(files, dirs, changed, touched_dirs):
    return any(c in files for c in changed) or any(d in dirs for d in touched_dirs)


rows = {"all": [], "docs": []}
by_step, docs_step = {}, {}
for r in revs:
    out = subprocess.run(["git", "diff-tree", "--no-commit-id", "-r", "--name-status", "-m",
                          "--first-parent", r], capture_output=True, text=True).stdout
    changed, touched = [], set()
    for line in out.splitlines():
        p = line.split("\t")
        changed += p[1:]
        if p[0][0] in "ADR":
            touched |= {os.path.dirname(q) or "." for q in p[1:]}
    if not changed:
        continue
    cost = 0.0
    for s, (files, dirs) in steps.items():
        if s in tiers:
            units, rest = tiers[s]
            ran = [u for u in units if hit(u[2], u[3], changed, touched)]
            c = sum(u[1] for u in ran) + (rest if ran else 0.0)
        else:
            c = secs[s] if hit(files, dirs, changed, touched) else 0.0
        cost += c
        by_step[s] = by_step.get(s, 0.0) + c
    rows["all"].append(cost)
    if all(c.startswith(("docs/", "book/")) or c.endswith(".md") for c in changed):
        rows["docs"].append(cost)
        for s, (files, dirs) in steps.items():
            if s in tiers:
                units, rest = tiers[s]
                ran = [u for u in units if hit(u[2], u[3], changed, touched)]
                c = sum(u[1] for u in ran) + (rest if ran else 0.0)
            else:
                c = secs[s] if hit(files, dirs, changed, touched) else 0.0
            docs_step[s] = docs_step.get(s, 0.0) + c

print(f"measured run: {total} s over {len(secs)} steps; "
      f"{'step keys only' if steps_only else 'per-unit keys for ' + (', '.join(sorted(tiers)) or 'no tier')}"
      f"{'; cargo-wide keys' if cargo_wide else ''}")
for k, label in (("all", "all commits"), ("docs", "docs-only commits")):
    v = rows[k]
    if v:
        m = sum(v) / len(v)
        print(f"{label}: {len(v)}, re-run {m:.0f} s of {total} ({100 * m / total:.1f}%)")
print("mean re-run per step, over all commits (largest ten):")
for s, c in sorted(by_step.items(), key=lambda x: -x[1])[:10]:
    print(f"  {s}: {c / max(1, len(rows['all'])):.0f} s of {secs[s]}")
print("mean re-run per step, over docs-only commits (largest five):")
for s, c in sorted(docs_step.items(), key=lambda x: -x[1])[:5]:
    print(f"  {s}: {c / max(1, len(rows['docs'])):.0f} s of {secs[s]}")
