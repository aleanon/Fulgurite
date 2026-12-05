#!/usr/bin/env bash
# M96/T96.2 (docs/plan-review-fixes-c2108d4e.md, R-j-text-1, R-j-widgets-1):
# every hand-written container in fulgurite-widgets and in core
# (crates/fulgurite/src, since M97/T97.5) is held to the two wrapper
# contracts, by a case per type in
# crates/fulgurite-shell/tests/wrapper_contract.rs.
#
# M57/B26's own-size rule (a wrapper lays its children out inside its own
# box, not across its offer) was fixed for the wrappers a review listed,
# then for Collapsible, then for Veil; R5 found RichTextEditor and Labelled
# still laying out across the offer, and PaneGrid routing no handlers at
# all. Each sweep was a hand-written list. So the family is enumerated here:
#
# 1. A type whose `impl Node` has a `layout` that lays out a child
#    (`<binding>.layout(`: a field, `self.<field>[..]`, or a binding
#    destructured from `self`, as core's `List` and `Dyn` lay out theirs;
#    not `cx` and not `self.layout(`, a probe asking its own layout) is a
#    hand-written container. Each must have an `own-size: <Type>` case.
#    Until M97/T97.5 (R-k-core-frame-2) only `self.<field>.layout(` in the
#    widgets crate was read, and `List` and `Dyn` laid out across their
#    offer unasked.
# 2. Of those, a type whose struct takes a `Widget` type parameter has
#    slots a caller fills, and each must have a `forwards: <Type>` case
#    (a probe button in every slot, clicked, its handler run).
#
# A type may be listed in ALLOW with a reason instead.
#
# Prints `containers N (own-size cases O), slotted S (forwards cases F)`.
set -euo pipefail
cd "$(dirname "$0")/.."

python3 - <<'PY'
import glob, re, sys

TEST = "crates/fulgurite-shell/tests/wrapper_contract.rs"
# (contract, Type) -> reason
ALLOW = {
}

impl_node = re.compile(r'^impl\b[^{]*?\bNode for (\w+)[^{]*\{', re.M)
# Any binding: `self.<field>.layout(`, `self.<field>[..].layout(`, and a
# field reached through a destructured binding (`let List { items, .. } =
# self; ... item.layout(`), which is how core's arena containers lay out.
lays = re.compile(r'\b(?!cx\b|self\.layout)\w+(?:\[[^\]]*\])?\.layout\(')
containers = {}  # type -> file
for path in sorted(glob.glob("crates/fulgurite-widgets/src/**/*.rs", recursive=True) + glob.glob("crates/fulgurite/src/**/*.rs", recursive=True)):
    s = open(path, encoding="utf-8").read()
    for m in impl_node.finditer(s):
        depth, i = 1, m.end()
        while depth and i < len(s):
            depth += {"{": 1, "}": -1}.get(s[i], 0)
            i += 1
        body = "\n".join(l.split("//", 1)[0] for l in s[m.end():i].split("\n"))
        if re.search(r'\bfn layout\(', body) and lays.search(body):
            containers.setdefault(m.group(1), path)

def generics(path, name):
    s = open(path, encoding="utf-8").read()
    m = re.search(rf'^pub struct {name}\s*<', s, re.M)
    if not m:
        return ""
    depth, i = 1, m.end()
    while depth and i < len(s):
        depth += {"<": 1, ">": -1}.get(s[i], 0)
        i += 1
    return s[m.end():i - 1]

slotted = sorted(t for t, p in containers.items() if re.search(r'\b[A-Z]\w*\s*:\s*(?:fulgurite::widget::)?Widget\b', generics(p, t)))
test = open(TEST, encoding="utf-8").read()
bad = []
own = fwd = 0
for t in sorted(containers):
    if re.search(rf'own-size: {t}\b', test):
        own += 1
    elif ("own-size", t) not in ALLOW:
        bad.append(f"{containers[t]}: `{t}` lays out its children by hand and has no `own-size: {t}` case in {TEST}")
for t in slotted:
    if re.search(rf'forwards: {t}\b', test):
        fwd += 1
    elif ("forwards", t) not in ALLOW:
        bad.append(f"{containers[t]}: `{t}` takes a widget slot and has no `forwards: {t}` case in {TEST}")

print(f"wrappers: containers {len(containers)} (own-size cases {own}), slotted {len(slotted)} (forwards cases {fwd}): {', '.join(slotted)}")
for b in bad:
    print(f"wrappers: {b}")
# Positive control: a scan that found no container would pass the loop.
if len(containers) < 20 or len(slotted) < 12:
    print(f"wrappers: found {len(containers)} containers and {len(slotted)} slotted, expected at least 20 and 12 -- the scan is blind", file=sys.stderr)
    sys.exit(1)
sys.exit(1 if bad else 0)
PY
