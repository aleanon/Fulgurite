#!/usr/bin/env bash
# M96/T96.4 (docs/plan-review-fixes-c2108d4e.md, R-j-critic-1, R-j-critic-2):
# every function that handles a pointer release handles its cancel.
#
# `Event::PointerCancel` ends a gesture and activates nothing (M44/T44.4):
# the pass clears the press and tells the capture holder, which may keep
# drag state of its own. M44/T44.4's sweep was a hand-written list, and R5
# found `Drag` and `PullToRefresh` keeping theirs through a cancel (a
# cancelled pull refreshed on the next tap). So the family is enumerated:
#
# 1. Every `fn` body under crates/*/src with a `PointerUp` match pattern
#    (`PointerUp { .. }`, or one followed by `=>`, `|` or a guard, or the
#    `=` of an `if let` / `let .. else` -- M97/T97.10, R-k-gates-3: a
#    pattern naming every field and bound by `if let` was not read) must
#    name `PointerCancel` in its code, or carry a `// pointer-cancel:`
#    comment saying why a cancel leaves it nothing to undo.
# 2. Every such body that names `PointerCancel` and receives a gesture (a
#    type's `on_event` or `feed`) must have a behaviour case, a `// cancel: <Type>`
#    marker in a test under crates/*/tests: a press, a cancel, and the
#    gesture's state asserted gone.
#
# The behaviour, for every catalogue receiver, is the event matrix's
# `cancel` sweep (crates/fulgurite-widgets/tests/event_matrix.rs, M97/T97.10):
# press, drag, cancel, release, against the same run never released. This
# scan stays (M97 Q9) for receivers no catalogue widget holds
# (`fulgurite::drag::Drag`, `gesture.rs`), and its markers stay for the
# receivers whose gesture the sweep's press points cannot reach (a
# scrollbar's thumb, a search field's ×; the sweep's rustdoc).
#
# Prints `pointer-cancel: N release sites (C handle a cancel, R say why
# not), T receivers (K cases)`. A positive control refuses fewer than 12 sites,
# so a broken scan cannot pass empty.
set -euo pipefail
cd "$(dirname "$0")/.."

python3 - <<'PY'
import glob, re, sys

fn_re = re.compile(r'\bfn (\w+)\s*(?:<[^{;]*?>)?\s*\(')
impl_re = re.compile(r'^\s*impl\b([^{;]*)\{', re.M)
# The methods that receive a gesture: a widget's `on_event`, a helper's
# `feed`. A getter on `Event` that names both is not a gesture holder.
RECEIVERS = {"on_event", "feed"}
release = re.compile(r'\bPointerUp\s*\{[^}]*(?:\.\.\s*\}|\}\s*(?:=>|\||if\b|=(?![=>])|else\b))')

def close(s, j):
    depth, i = 1, j + 1
    while depth and i < len(s):
        depth += {"{": 1, "}": -1}.get(s[i], 0)
        i += 1
    return i

tests = "".join(open(p, encoding="utf-8").read() for p in sorted(glob.glob("crates/*/tests/**/*.rs", recursive=True)))
sites, bad = [], []
handled = reasoned = typed = cased = 0
for path in sorted(glob.glob("crates/*/src/**/*.rs", recursive=True)):
    s = open(path, encoding="utf-8").read()
    impls = []
    for m in impl_re.finditer(s):
        head = m.group(1)
        t = re.search(r'\bfor\s+(?:[\w:]+::)?(\w+)', head) or re.search(r'^\s*(?:<.*?>\s*)?(?:[\w:]+::)?(\w+)', head)
        impls.append((m.end() - 1, close(s, m.end() - 1), t.group(1) if t else "?"))
    for m in fn_re.finditer(s):
        j = s.find("{", m.end())
        semi = s.find(";", m.end())
        if j < 0 or (0 <= semi < j):
            continue
        body = s[j:close(s, j)]
        code = "\n".join(l.split("//", 1)[0] for l in body.split("\n"))
        if not release.search(code):
            continue
        line = s[:m.start()].count("\n") + 1
        owner = [t for a, b, t in impls if a < m.start() < b]
        where = f"{path}:{line} `{(owner[-1] + '::') if owner else ''}{m.group(1)}`"
        sites.append(where)
        if "PointerCancel" in code:
            handled += 1
            if owner and m.group(1) in RECEIVERS:
                typed += 1
                if re.search(rf'//\s*cancel:\s*{owner[-1]}\b', tests):
                    cased += 1
                else:
                    bad.append(f"{where} handles a cancel and no test under crates/*/tests carries a `// cancel: {owner[-1]}` case")
        elif re.search(r'//\s*pointer-cancel:\s*\S', body):
            reasoned += 1
        else:
            bad.append(f"{where} handles a release and not a cancel (handle `PointerCancel`, or say why not with `// pointer-cancel: <reason>`)")

print(f"pointer-cancel: {len(sites)} release sites ({handled} handle a cancel, {reasoned} say why not), {typed} receivers ({cased} cases)")
for b in bad:
    print(f"pointer-cancel: {b}")
# Positive control: a scan that found no release site would pass the loop.
if len(sites) < 12:
    print(f"pointer-cancel: found {len(sites)} release sites, expected at least 12 -- the scan is blind", file=sys.stderr)
    sys.exit(1)
sys.exit(1 if bad else 0)
PY
