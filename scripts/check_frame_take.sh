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
# Prints `frame-take: N takes (F flags, P put back, R say why)`. A positive
# control refuses fewer than 6, so a broken scan cannot pass empty.
set -euo pipefail
cd "$(dirname "$0")/.."

python3 - <<'PY'
import re, sys

FILES = [
    "crates/fulgurite-shell/src/hooks.rs",
    "crates/fulgurite-shell/src/lib.rs",
    "crates/fulgurite-shell/src/software.rs",
    "crates/fulgurite/src/driver.rs",
    "crates/fulgurite/src/pass.rs",
]
fn_re = re.compile(r'\bfn \w+\s*(?:<[^{;]*?>)?\s*\(')
take_re = re.compile(r'\b(?:core|std)::mem::take\(\s*(?:&mut\s+)?([^()]*?)\s*\)')

def close(s, j):
    depth, i = 1, j + 1
    while depth and i < len(s):
        depth += {"{": 1, "}": -1}.get(s[i], 0)
        i += 1
    return i

n = flags = put = said = 0
bad = []
for path in FILES:
    s = open(path, encoding="utf-8").read()
    lines = s.split("\n")
    spans = []
    for m in fn_re.finditer(s):
        j = s.find("{", m.end()); semi = s.find(";", m.end())
        if j < 0 or (0 <= semi < j):
            continue
        spans.append((j, close(s, j)))
    for m in take_re.finditer(s):
        ln = s[:m.start()].count("\n")
        if lines[ln].lstrip().startswith("//"):
            continue
        n += 1
        place = m.group(1).lstrip("*").strip()
        before = s[s.rfind("\n", 0, m.start()) + 1:m.start()]
        if re.search(r'\bif\s+(?:!\s*)?$', before):
            flags += 1
            continue
        body = [b for a, b in spans if a < m.start() < b]
        end = min(body) if body else len(s)
        rest = s[m.end():end]
        if re.search(r'\*?\s*' + re.escape(place) + r'\s*=(?!=)', rest):
            put += 1
            continue
        if any(re.search(r'//\s*take:\s*\S', lines[k]) for k in range(max(0, ln - 2), ln + 1)):
            said += 1
            continue
        bad.append(f"{path}:{ln + 1} takes `{place}` and never puts it back: drain it in place (`.drain(..)`), restore it, or say why with `// take: <reason>`")

print(f"frame-take: {n} takes ({flags} flags, {put} put back, {said} say why)")
if n < 6:
    print(f"frame-take: found {n} takes, expected at least 6 -- the scan is blind", file=sys.stderr)
    sys.exit(1)
for b in bad:
    print(b)
sys.exit(1 if bad else 0)
PY
