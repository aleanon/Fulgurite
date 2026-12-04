#!/usr/bin/env bash
# M96/T96.14 (docs/plan-review-fixes-c2108d4e.md, R-j-style-2): every
# `arena_mut` answers by its index alone, never by its content.
#
# `List::arena_mut` began with `items.first()?`, so an empty list answered
# no arena and the sheet lint (`lint_sheet_deep`, W1010) never saw its row
# template: a rule styling its rows was reported Unmatched at startup and
# stayed reported after rows arrived. The family is enumerated, not listed:
# every `fn arena_mut` body under crates/*/src, comments stripped, must
#
# 1. use no `?` (an early `None` that depends on what the owner holds), and
# 2. return `None` only under a guard on the index (`if a != 0`, `if a >= ..`).
#
# Forwarding (`self.rows.arena_mut(a)`) passes: the owner it forwards to is
# in the family too. Prints `arena-mut: N owners (F forward)`. A positive
# control refuses fewer than 6, so a broken scan cannot pass empty.
set -euo pipefail
cd "$(dirname "$0")/.."

python3 - <<'PY'
import glob, re, sys

def close(s, j):
    depth, i = 1, j + 1
    while depth and i < len(s):
        depth += {"{": 1, "}": -1}.get(s[i], 0)
        i += 1
    return i

sites, forward, bad = 0, 0, []
for path in sorted(glob.glob("crates/*/src/**/*.rs", recursive=True)):
    s = open(path, encoding="utf-8").read()
    for m in re.finditer(r'\bfn arena_mut\s*\(', s):
        j = s.find("{", m.end())
        semi = s.find(";", m.end())
        if j < 0 or (0 <= semi < j):
            continue
        line = s[:m.start()].count("\n") + 1
        body = s[j:close(s, j)]
        code = "\n".join(l.split("//", 1)[0] for l in body.split("\n"))
        code = re.sub(r'"(?:\\.|[^"\\])*"', '""', code)
        where = f"{path}:{line}"
        sites += 1
        if re.search(r'\.arena_mut\(\s*a\s*\)', code):
            forward += 1
        if "?" in code:
            bad.append(f"{where} `arena_mut` uses `?`: an owner answers by its index alone, never by what it holds (an empty one must still show its template)")
        for r in re.finditer(r'return\s+None', code):
            head = code[:r.start()]
            cond = re.findall(r'\bif\s+([^{]*)\{\s*$', head)
            if not cond or not re.match(r'\s*a\s*(!=|>=|>)', cond[-1]):
                bad.append(f"{where} `arena_mut` returns None other than under a guard on the index (`if a != 0`)")

print(f"arena-mut: {sites} owners ({forward} forward)")
if sites < 6:
    print(f"arena-mut: found {sites} `fn arena_mut` bodies, expected at least 6 -- the scan is blind", file=sys.stderr)
    sys.exit(1)
for b in bad:
    print(b)
sys.exit(1 if bad else 0)
PY
