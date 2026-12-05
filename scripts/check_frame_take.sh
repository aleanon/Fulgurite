#!/usr/bin/env bash
# M96/T96.12 (docs/plan-review-fixes-c2108d4e.md, R-j-shell-2): a buffer the
# frame path keeps is drained in place, never taken.
#
# `after_dispatch` delivered visibility changes with
# `mem::take(self.view_pending)`, which moved the Vec out and freed it, so the
# next change allocated again: one allocation and one free per frame on which
# a watched node crossed the fold, a frame kind no alloc-gate arm covered.
# The family is enumerated: every `mem::take(` in the frame path's files
# (FILES below) must be one of
#
# 1. a flag read and cleared (`if mem::take(..)`),
# 2. a buffer put back in the same function (`<place> = ..` after the take),
# 3. or carry a `// take: <reason>` comment on its line or the two above,
#    saying why it keeps no buffer the frame reuses.
#
# Since M97/T97.13 (R-k-shell-3) a take is any spelling below (SPELLINGS),
# in every source file of the frame's crates; the behaviour is
# crates/fulgurite-shell/tests/alloc_gate.rs, one arm per event variant.
#
# Prints `frame-take: N takes (F flags, P put back, R say why)`. A positive
# control refuses fewer than 6, so a broken scan cannot pass empty.
set -euo pipefail
cd "$(dirname "$0")/.."

python3 - <<'PY'
import re, sys

import glob
# Since M97/T97.13 (R-k-shell-3) every source file of the crates a frame
# runs through: the core, the shell, and the two window and GPU crates. The
# list of five was the files R-j-shell-2 was found in.
FILES = sorted(
    f
    for c in ("fulgurite", "fulgurite-shell", "fulgurite-wgpu", "fulgurite-winit")
    for f in glob.glob(f"crates/{c}/src/**/*.rs", recursive=True)
)
fn_re = re.compile(r'\bfn \w+\s*(?:<[^{;]*?>)?\s*\(')
# Every spelling of "move the buffer out" (M97/T97.13, R-k-shell-3), each
# naming the place it empties; `mem::take` alone was read until then:
#   `mem::take(&mut x)` with or without a `core::`/`std::` path,
#   `take(&mut x)` where the file imports `mem::take`,
#   `mem::replace(&mut x, <anything>)`,
#   `x.split_off(0)`,
#   `x.drain(..).collect()` (drained in place, then a new collection).
SPELLINGS = [
    ("mem::take", re.compile(r'\b(?:(?:core|std)::)?mem::take\(\s*(?:&mut\s+)?([^()]*?)\s*\)')),
    ("mem::replace", re.compile(r'\b(?:(?:core|std)::)?mem::replace\(\s*(?:&mut\s+)?([^(),]*?)\s*,')),
    ("split_off(0)", re.compile(r'([\w.\[\]]+?)\s*\.\s*split_off\(\s*0\s*\)')),
    ("drain(..).collect()", re.compile(r'([\w.\[\]]+?)\s*\.\s*drain\(\s*\.\.\s*\)\s*\.\s*collect\b')),
]
imported_take = re.compile(r'^\s*use\s+(?:core|std)::mem::(?:take\b|\{[^}]*\btake\b)', re.M)
bare_take = re.compile(r'(?<![\w:.])take\(\s*(?:&mut\s+)?([^()]*?)\s*\)')

def close(s, j):
    depth, i = 1, j + 1
    while depth and i < len(s):
        depth += {"{": 1, "}": -1}.get(s[i], 0)
        i += 1
    return i

n = flags = put = said = 0
seen = {name: 0 for name, _ in SPELLINGS}
seen["take (imported)"] = 0
bad = []
for path in FILES:
    s = open(path, encoding="utf-8").read()
    lines = s.split("\n")
    pats = list(SPELLINGS)
    if imported_take.search(s):
        pats.append(("take (imported)", bare_take))
    spans = []
    for m in fn_re.finditer(s):
        j = s.find("{", m.end()); semi = s.find(";", m.end())
        if j < 0 or (0 <= semi < j):
            continue
        spans.append((j, close(s, j)))
    hits = sorted(((m, name) for name, pat in pats for m in pat.finditer(s)), key=lambda h: h[0].start())
    for m, name in hits:
        ln = s[:m.start()].count("\n")
        if lines[ln].lstrip().startswith("//") or "///" in lines[ln] or "//!" in lines[ln]:
            continue
        n += 1
        seen[name] += 1
        place = m.group(1).lstrip("*").strip()
        before = s[s.rfind("\n", 0, m.start()) + 1:m.start()]
        if name in ("mem::take", "take (imported)") and re.search(r'\bif\s+(?:!\s*)?$', before):
            flags += 1
            continue
        body = [b for a, b in spans if a < m.start() < b]
        end = min(body) if body else len(s)
        rest = s[m.end():end]
        # A collected drain allocates however the source is treated, so
        # only a reason passes it.
        if name != "drain(..).collect()" and re.search(r'\*?\s*' + re.escape(place) + r'\s*=(?!=)', rest):
            put += 1
            continue
        if any(re.search(r'//\s*take:\s*\S', lines[k]) for k in range(max(0, ln - 2), ln + 1)):
            said += 1
            continue
        bad.append(f"{path}:{ln + 1} takes `{place}` and never puts it back ({name}): drain it in place (`.drain(..)`), restore it, or say why with `// take: <reason>`")

print(f"frame-take: {n} takes ({flags} flags, {put} put back, {said} say why) in {len(FILES)} files")
print("frame-take: spellings recognised: " + ", ".join(f"`{k}` {v}" for k, v in seen.items()))
if n < 6:
    print(f"frame-take: found {n} takes, expected at least 6 -- the scan is blind", file=sys.stderr)
    sys.exit(1)
for b in bad:
    print(b)
sys.exit(1 if bad else 0)
PY
