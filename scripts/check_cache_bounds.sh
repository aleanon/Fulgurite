#!/usr/bin/env bash
# M96/T96.11 (docs/plan-review-fixes-c2108d4e.md, R-j-gpu-2): every map a
# renderer keeps across frames says what bounds its memory.
#
# The GPU's placed-run cache was bounded by count, and an entry was as large
# as its run: one 2,000-character run changing every frame kept 186.8 MB
# (docs/results-gpu.md, "The placed-run cache's bytes"). The family is
# enumerated, not listed: every `HashMap<` or `BTreeMap<` struct field in the
# renderers' sources (crates/fulgurite-wgpu/src, crates/fulgurite-shell/src)
# must carry a `bound:` line in the comment block above it, naming what
# bounds its *bytes* (a byte budget, an atlas's texels, a key set the
# application owns, a per-frame clear). A count alone is a bound on bytes
# only when every entry is one size, and the line says so.
#
# Since M97/T97.12 (R-k-shell-2) sets and buffer-owning `Vec`s count too,
# behind any wrapper (`WRAP` below), and the behaviour is the churn gate,
# crates/fulgurite-shell/tests/churn.rs and crates/fulgurite-wgpu/tests/churn.rs.
#
# Prints `cache-bounds: N maps (B say their bound)`. A positive control
# refuses fewer than 6, so a broken scan cannot pass empty.
set -euo pipefail
cd "$(dirname "$0")/.."

python3 - <<'PY'
import glob, re, sys

# Since M97/T97.12 (R-k-shell-2) a store is any of these, behind any
# wrapper (`Mutex<..>`, `RefCell<..>`, `Option<..>`, `Arc<..>`, ...): a
# map or a set, or a `Vec` whose element owns a buffer (`Vec<(u64,
# Vec<u8>)>`, a `Vec<String>`), which grows as a map does. A plain `Vec` of
# values is a frame's scratch, cleared and reused, and is not read here.
WRAP = r'(?:(?:std::sync::|std::cell::|std::rc::|core::cell::|alloc::sync::)?(?:Mutex|RwLock|RefCell|Cell|Option|Arc|Rc|Box)\s*<\s*)*'
KIND = (r'(?:std::collections::|alloc::collections::)?(?:HashMap|BTreeMap|HashSet|BTreeSet)<'
        r'|(?:std::vec::|alloc::vec::)?Vec<(?=[^;]*\b(?:Vec|String|Box)\b)')
field = re.compile(r'^\s*(?:pub(?:\([^)]*\))?\s+)?(\w+)\s*:\s*' + WRAP + r'(?:' + KIND + r')')
n, said, bad = 0, 0, []
for path in sorted(glob.glob("crates/fulgurite-wgpu/src/**/*.rs", recursive=True) + glob.glob("crates/fulgurite-shell/src/**/*.rs", recursive=True)):
    lines = open(path, encoding="utf-8").read().split("\n")
    for i, l in enumerate(lines):
        m = field.match(l)
        if not m or l.rstrip().endswith(";"):
            continue
        n += 1
        k = i - 1
        block = []
        while k >= 0 and (lines[k].lstrip().startswith("//") or lines[k].lstrip().startswith("#[")):
            block.append(lines[k]); k -= 1
        if any(re.search(r'\bbound:\s*\S', b) for b in block):
            said += 1
        else:
            bad.append(f"{path}:{i + 1} `{m.group(1)}` is a map kept across frames with no `bound:` line saying what bounds its bytes")

print(f"cache-bounds: {n} maps ({said} say their bound)")
if n < 6:
    print(f"cache-bounds: found {n} maps, expected at least 6 -- the scan is blind", file=sys.stderr)
    sys.exit(1)
for b in bad:
    print(b)
sys.exit(1 if bad else 0)
PY
