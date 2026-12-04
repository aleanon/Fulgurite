#!/usr/bin/env bash
# M96/T96.1 (docs/plan-review-fixes-c2108d4e.md, R-j-frame-1, R-j-frame-4):
# every path that dispatches an event marks what consumed it.
#
# A node that consumed an event may have changed what its layout resolves,
# so a bounded host must lay it out again; an unmarked consumer paints last
# frame's look under `Boundaries` and is right under `Everything`. Two paths
# did not mark: M95/T95.10's re-hover discarded `dispatch_now`'s answer
# (R-j-frame-1), and the visibility delivery marked the nodes *appended*
# to the de-duplicated, eight-slot `Consumed` set since it began
# (R-j-frame-4, the shape T95.10's `Consumed::mark`/`taker_since` replaced).
# So the family is enumerated here, over crates/*/src:
#
# 1. A call that dispatches -- `dispatch_now(`, `deliver(`,
#    `dispatch_overlaid_into(`, `request_context_at(` -- must use its
#    answer: a statement that is the bare call is refused, unless listed in
#    ALLOW with a reason.
# 2. Nothing outside the pass reads `nodes().len()` of a `Consumed` as a
#    mark: ask `Consumed::mark` and `taker_since`.
#
# What each path's consequence is, under both strategies and the shadow
# oracle, is crates/fulgurite-shell/tests/consumers_marked.rs.
#
# Prints `dispatch calls N (answer used U, allowed A), length reads L`.
set -euo pipefail
cd "$(dirname "$0")/.."

python3 - <<'PY'
import glob, re, sys

# path:fn  reason
ALLOW = {
    "crates/fulgurite-shell/src/lib.rs:paste_as_typing": "the release of an Enter the paste pressed goes to the "
        "focused field that took the press, and a press that landed set `handled`, so `mark_handled` marks the "
        "whole set after the loop",
    "crates/fulgurite/src/pass.rs:tell_focus": "`Event::Focus` bubbles from the old or new holder, and both "
        "holders are marked by whoever moved focus (`mark_pointer_focus`, the driver's `focus_moved`); an "
        "ancestor is on the layout walk to that mark. M94's R-h-frame-2 closed not-reproduced on this",
}

call = re.compile(r'(?<![\w])(?:[\w.]*\.)?(?:pass::)?(dispatch_now|deliver|dispatch_overlaid_into|request_context_at)\(')
defn = re.compile(r'\bfn\s+(dispatch_now|deliver|dispatch_overlaid_into|request_context_at)\b')
fn_start = re.compile(r'^\s*(?:pub(?:\([^)]*\))?\s+)?(?:const\s+)?fn\s+(\w+)')
length = re.compile(r'\.nodes\(\)\.len\(\)')

calls = used = allowed = lens = 0
bad = []
for path in sorted(glob.glob("crates/*/src/**/*.rs", recursive=True)):
    lines = open(path, encoding="utf-8").read().split("\n")
    for n, line in enumerate(lines):
        code = line.split("//", 1)[0]
        if not code.strip():
            continue
        fn = next((fn_start.match(lines[k]).group(1) for k in range(n, -1, -1) if fn_start.match(lines[k])), "?")
        if path != "crates/fulgurite/src/pass.rs" and length.search(code):
            lens += 1
            bad.append(f"{path}:{n + 1}: `{fn}` reads the consumed set's length as a mark; ask `Consumed::mark` and `taker_since`")
        m = call.search(code)
        if not m or defn.search(code):
            continue
        calls += 1
        stmt = code.strip()
        bare = stmt.startswith(m.group(0).strip()) and stmt.endswith(");")
        if not bare:
            used += 1
        elif f"{path}:{fn}" in ALLOW:
            allowed += 1
        else:
            bad.append(f"{path}:{n + 1}: `{fn}` discards what `{m.group(1)}` answered; mark what it consumed")

print(f"dispatch-marks: dispatch calls {calls} (answer used {used}, allowed {allowed}), length reads {lens}")
for b in bad:
    print(f"dispatch-marks: {b}")
# Positive control: a scan that matched no call would pass the loop.
if calls < 8:
    print(f"dispatch-marks: found {calls} dispatch calls, expected at least 8 -- the scan is blind", file=sys.stderr)
    sys.exit(1)
sys.exit(1 if bad else 0)
PY
