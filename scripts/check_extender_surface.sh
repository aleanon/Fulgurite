#!/usr/bin/env bash
# M92/T92.94 (R-g-trait-9): a widget written outside the framework names
# no hidden item of the core.
#
# WHY. A leaf was always cheap to write from the documented surface. A
# container was not: its node table and seed table are spliced from its
# child's, and the two functions that splice (`splice_child`,
# `splice_seeds`) and the helpers every wrapper's layout calls
# (`hide_subtree`, `within_own_size`) were `#[doc(hidden)] pub`. So the
# extension point a third party most needs rested on items rustdoc does
# not show and nothing promised to keep. Every wrapper in
# `fulgurite-widgets` used them; a crate outside could only by reading
# the source.
#
# WHAT. `fixtures/widget-ext` is a widget crate outside the framework: a
# leaf and a one-child container, the two the book's chapter builds. Over
# its sources:
#
#   1. No identifier in its code is the name of a `#[doc(hidden)]` item
#      of `crates/fulgurite/src`. Each hit is named with its line.
#   2. The setup: the core has at least HIDDEN_MIN hidden items (a parse
#      that went blind finds none and would pass everything), and the
#      fixture has a hand-written container (an `impl .. Node for` whose
#      body routes `node_mut` to a child), so the rule has the case it is
#      for in front of it.
set -euo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"

python3 - <<'PY'
import glob, os, re, sys

sys.path.insert(0, "scripts/lib")
import rustsrc  # noqa: E402

MIN = int(os.environ.get("HIDDEN_MIN", "8"))
ITEM = re.compile(
    r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:const\s+|unsafe\s+)?(?:fn|struct|trait|type|const|static|mod|enum)\s+(\w+)"
    r"|^\s*macro_rules!\s*(\w+)")

hidden = {}
for path in sorted(glob.glob("crates/fulgurite/src/*.rs")):
    lines = open(path, encoding="utf-8").read().split("\n")
    for n, line in enumerate(lines):
        if line.strip() != "#[doc(hidden)]":
            continue
        # The item: the next line that is not an attribute or a comment.
        for k in range(n + 1, min(n + 8, len(lines))):
            t = lines[k].strip()
            if not t or t.startswith("#[") or t.startswith("//"):
                continue
            m = ITEM.match(lines[k])
            if m:
                hidden[m.group(1) or m.group(2)] = f"{path}:{k + 1}"
            break

files = sorted(glob.glob("fixtures/widget-ext/src/**/*.rs", recursive=True))
bad = 0
containers = 0
for path in files:
    code, _ = rustsrc.split(open(path, encoding="utf-8").read())
    if re.search(r"impl\b[^{;]*\bNode\s+for\b", code) and re.search(r"\.node_mut\(", code):
        containers += 1
    for n, line in enumerate(code.split("\n"), 1):
        for word in set(re.findall(r"\b[A-Za-z_]\w*\b", line)):
            if word in hidden:
                print(f"extender-surface: {path}:{n}: `{word}` is `#[doc(hidden)]` in the core ({hidden[word]})")
                bad += 1

print(f"extender-surface: {len(hidden)} hidden items in the core (must be >= {MIN}); "
      f"{len(files)} files of fixtures/widget-ext, {containers} with a hand-written container (must be >= 1); "
      f"{bad} hidden name(s) used / bound 0")
if len(hidden) < MIN:
    sys.exit("extender-surface: the core's hidden items were not found -- the check is blind")
if containers < 1:
    sys.exit("extender-surface: fixtures/widget-ext has no hand-written container -- the rule has nothing to hold")
if bad:
    sys.exit("extender-surface: a widget outside the framework must be writable from documented items: "
             "document the item (and say what it promises), or give the fixture a documented way to do the same")
PY
