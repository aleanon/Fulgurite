#!/usr/bin/env bash
# M61/T61.5, T61.0's item 5 (docs/plan-lss.md): **every `.lss` in the
# repository is read both ways by some test** -- through `include_lss!`
# and through `lss::load` -- so the two lowerings are held to each other
# on every sheet that exists, not on the ones someone remembered.
#
# A sheet counts as covered when one `.rs` file, read as **code** (comments
# blanked by scripts/lib/rustsrc.py), holds an `include_lss!` of it, calls
# `lss::load(`, and names it again in a string literal that is not an
# `include_lss!` argument -- the path the load is given. Both paths are
# **resolved**, not compared by basename: an `include_lss!` path from the
# invoking file's directory (as the macro reads it), the other from the
# repository root, the file's crate (`concat!(env!("CARGO_MANIFEST_DIR"),
# "/app.lss")`) or the file's directory. Until M91 (R-l-6) it keyed on the
# basename and on the substring `load(` anywhere, so `#[reload(keep)]`
# and a doc comment naming `app.lss` covered every `app.lss` in the
# repository with no comparison left (plant
# `lss-load-dropped-beside-reload`). The refusal cases
# under crates/fulgurite-macros/tests/ui-lss/ (`fail_*`, `tree_fail_*`)
# are not sheets the macro accepts; `tests/lss_parity.rs` compares load's
# refusals with their pinned .stderr instead, and this counts them apart.
#
# No compile: it reads files. Prints every sheet's verdict beside the
# count, so a new file with no test is named.
set -uo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"
export LC_ALL=C

python3 - <<'PY'
import os, re, subprocess, sys
files = subprocess.run(["git", "ls-files", "--cached", "--others", "--exclude-standard"],
                       capture_output=True, text=True, check=True).stdout.split("\n")
sheets = [f for f in files if f.endswith(".lss")]
refusals = [f for f in sheets if re.search(r"tests/ui-lss/(fail|tree_fail)_[^/]*\.lss$", f)]
accepted = [f for f in sheets if f not in refusals]
rs = [f for f in files if f.endswith(".rs") and os.path.exists(f)]

sys.path.insert(0, "scripts/lib")
import rustsrc

def crate_of(path):
    d = os.path.dirname(path)
    while d and not os.path.exists(os.path.join(d, "Cargo.toml")):
        d = os.path.dirname(d)
    return d

def norm(p):
    return os.path.normpath(p)

INCLUDE = re.compile(r'include_lss!\s*\(\s*[^,()]+,\s*"([^"]+)"')
LOAD = re.compile(r'\blss::load\s*\(')
STRING = re.compile(r'"([^"\n]*\.lss)"')

covered = {}
for f in rs:
    src = open(f, encoding="utf-8", errors="replace").read()
    code = rustsrc.split(src)[0]
    if not LOAD.search(code):
        continue
    text = rustsrc.split(src, keep_literals=True)[0]
    here, crate = os.path.dirname(f), crate_of(f)
    inc, spans = set(), []
    for m in INCLUDE.finditer(text):
        inc.add(norm(os.path.join(here, m.group(1))))
        spans.append(m.span(1))
    named = set()
    for m in STRING.finditer(text):
        if any(a <= m.start(1) < b for a, b in spans):
            continue
        lit = m.group(1)
        for cand in (lit, os.path.join(crate, lit.lstrip("/")), os.path.join(here, lit)):
            named.add(norm(cand))
    for sheet in inc & named:
        covered.setdefault(sheet, set()).add(f)

rc, both_ways = 0, 0
for s in sorted(accepted):
    where = covered.get(norm(s), set())
    if where:
        both_ways += 1
        print(f"lss-coverage: {s}: both ways in {', '.join(sorted(where))}")
    else:
        print(f"lss-coverage: {s}: NOT compared -- no .rs file holds an include_lss! of it, an lss::load( call and its path again in code",
              file=sys.stderr)
        rc = 1
print(f"lss-coverage: {len(accepted)} sheets, {both_ways} compared both ways (bound: all {len(accepted)}); "
      f"{len(refusals)} refusal cases, compared with their .stderr by crates/fulgurite-shell/tests/lss_parity.rs")
if not accepted:
    print("lss-coverage: found no .lss sheet -- the listing is wrong, so the check proves nothing", file=sys.stderr)
    rc = 1
sys.exit(rc)
PY
