#!/usr/bin/env bash
# M96/T96.0 (docs/plan-review-fixes-c2108d4e.md, R-j-frame-2, R-j-frame-3):
# every overlay rule about focus asks for the topmost NON-PASSIVE overlay,
# through `pass::top_active`, and each one is exercised with a passive
# overlay open on top.
#
# The rules used to read the topmost entry of any kind -- `ov.entry(ov.len()
# - 1)` -- and a tooltip, which opens whenever its control has keyboard
# focus, is often that entry. M95's sweep fixed the passivity rule at the
# sites it listed by hand and missed two. So the family is enumerated here:
#
# 1. A read of an overlay sink's last entry (`<x>.at(<x>.len() - 1)` or
#    `.entry(..)`, where `<x>` names an overlay sink) in production code
#    (crates/*/src) is refused, except Escape's: the line directly after a
#    `Key::Escape` match, which addresses the topmost entry of any kind on
#    purpose (WCAG 1.4.13; `pass::top_active`'s rustdoc).
# 2. Every fn that calls `top_active(` must have a `site: <fn>` marker in
#    crates/fulgurite-shell/tests/overlay_passive_tip.rs, the test that runs
#    its rule with a passive overlay open; and `site: overlaid` covers the
#    Escape exception.
#
# Prints `callers N, last-entry reads M (Escape E)`; at landing the callers
# were 4 (overlaid, paint_focus_ring, settle_overlay_focus, pump).
set -euo pipefail
cd "$(dirname "$0")/.."

python3 - <<'PY'
import glob, re, sys

TEST = "crates/fulgurite-shell/tests/overlay_passive_tip.rs"
last = re.compile(r'\b(\w*ov\w*)\.(?:at|entry)\(\s*(?:self\.)?\1\.len\(\)\s*-\s*1\s*\)')
call = re.compile(r'(?<![\w])(?:pass::)?top_active\(')
fn_start = re.compile(r'^\s*(?:pub(?:\([^)]*\))?\s+)?(?:const\s+)?fn\s+(\w+)')

callers = {}  # fn -> first site
reads = escape = 0
bad = []
for path in sorted(glob.glob("crates/*/src/**/*.rs", recursive=True)):
    lines = open(path, encoding="utf-8").read().split("\n")
    for n, line in enumerate(lines):
        code = line.split("//", 1)[0]
        if not code.strip():
            continue
        fn = next((fn_start.match(lines[k]).group(1) for k in range(n, -1, -1) if fn_start.match(lines[k])), "?")
        if last.search(code.replace("self.", "")):
            reads += 1
            prev = next((lines[k] for k in range(n - 1, -1, -1) if lines[k].strip() and not lines[k].strip().startswith("//")), "")
            if "Key::Escape" in prev:
                escape += 1
            else:
                bad.append(f"{path}:{n + 1}: `{fn}` reads the last overlay entry; ask `pass::top_active` for the topmost non-passive one")
        if call.search(code) and not re.search(r'\bfn\s+top_active\b', code):
            callers.setdefault(fn, f"{path}:{n + 1}")

test = open(TEST, encoding="utf-8").read()
for fn, at in sorted(callers.items()):
    if not re.search(rf'site: {re.escape(fn)}\b', test):
        bad.append(f"{at}: `{fn}` asks `top_active` and has no `site: {fn}` case in {TEST}")
if escape and not re.search(r'site: overlaid\b', test):
    bad.append(f"Escape's last-entry read has no `site: overlaid` case in {TEST}")

print(f"overlay-top: callers {len(callers)} ({', '.join(sorted(callers))}), last-entry reads {reads} (Escape {escape})")
for b in bad:
    print(f"overlay-top: {b}")
# Positive control: a scan that found no site would pass the loop. The
# rules are four plus Escape, whichever way each one is written.
if len(callers) + reads < 5 or escape != 1:
    print(f"overlay-top: expected at least five sites, Escape's among them; found {len(callers)} callers and {reads} reads ({escape} Escape) -- the scan is blind", file=sys.stderr)
    sys.exit(1)
sys.exit(1 if bad else 0)
PY
