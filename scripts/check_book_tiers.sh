#!/usr/bin/env bash
# M94/T94.23 (R-h-embedded-4): the book's tier block and tier table say
# what crates/fulgurite/Cargo.toml says.
#
# WHY. book/src/embedded.md printed `default = ["std"]` and
# `std = ["alloc"]` against a manifest whose `std` also turns on
# `rich-style`, and its "what is available at each tier" table said the
# lower tiers lose only the escape hatches -- so a firmware author was not
# told that limits, justify, row gaps, overflow, decoration and text-align
# are stored and not applied below `std`, with nothing to warn (W1010 is a
# std lint). Two hand-written copies of one fact drift; this reads both.
#
# WHAT.
#  1. Every `name = [..]` line in the chapter's ```text block under
#     "## Three tiers" lists exactly the manifest's features for `name`,
#     in order; at least the three tiers are printed.
#  2. Every feature a tier (`std`, `alloc`) turns on that is not itself a
#     tier -- `std`'s `rich-style` -- is named, backticked, in the tier
#     table. `default` is not a row of it; its extras are held by 1.
set -euo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"

python3 - "${1:-crates/fulgurite/Cargo.toml}" "${2:-book/src/embedded.md}" <<'PY'
import re, sys
manifest, book = sys.argv[1], sys.argv[2]
TIERS = ("default", "std", "alloc")

feats, on = {}, False
for line in open(manifest, encoding="utf-8"):
    s = line.strip()
    if s.startswith("["):
        on = s == "[features]"
        continue
    m = re.match(r'^([A-Za-z0-9_-]+)\s*=\s*\[(.*)\]\s*(#.*)?$', s) if on else None
    if m:
        feats[m.group(1)] = re.findall(r'"([^"]+)"', m.group(2))
missing = [t for t in TIERS if t not in feats]
if missing:
    sys.exit(f"book-tiers: {manifest} has no {missing} in [features] -- the parse is blind")

text = open(book, encoding="utf-8").read()
sec = re.search(r'^## Three tiers.*?^```text\n(.*?)^```', text, re.S | re.M)
if not sec:
    sys.exit(f"book-tiers: {book} has no ```text block under '## Three tiers'")
printed = {}
for l in sec.group(1).splitlines():
    m = re.match(r'^([A-Za-z0-9_-]+)\s*=\s*\[(.*)\]\s*$', l.strip())
    if m:
        printed[m.group(1)] = re.findall(r'"([^"]+)"', m.group(2))

bad = 0
for t in TIERS:
    if t not in printed:
        print(f"book-tiers: {book}'s tier block prints no `{t}` line")
        bad += 1
for name, got in printed.items():
    want = feats.get(name)
    if want is None:
        print(f"book-tiers: {book} prints `{name}`, which the manifest has no feature for")
        bad += 1
    elif got != want:
        print(f"book-tiers: {book} prints {name} = {got}; the manifest says {want}")
        bad += 1

table = re.search(r'^## What is available at each tier\n(.*?)(?=^## )', text, re.S | re.M)
if not table:
    sys.exit(f"book-tiers: {book} has no '## What is available at each tier' section")
rows = "\n".join(l for l in table.group(1).splitlines() if l.startswith("|"))
implied = sorted({f for t in ("std", "alloc") for f in feats[t] if f not in TIERS})
for f in implied:
    if f"`{f}`" not in rows:
        print(f"book-tiers: a tier turns on `{f}` and the tier table never names it")
        bad += 1

print(f"book-tiers: {len(printed)} tier lines printed, {len(implied)} implied feature(s) {implied}, {bad} disagreement(s) (bound 0)")
sys.exit(1 if bad else 0)
PY
