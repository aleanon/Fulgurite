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
#    answer. Read over statements, not lines (M97/T97.9, R-k-gates-2): a
#    statement that throws the answer away is refused in any of the
#    spellings DISCARDS names (a bare call on one line or several, `let _
#    =`, `let _: T =`, `_ =`, `let _name =`), whatever the receiver chain.
#    The four are `#[must_use]`, and the dispatching modules deny clippy's
#    `let_underscore_must_use`, so rustc and clippy refuse three of the
#    five; `_ =` and `let _name =` pass both, which is why this scan stays
#    (M97 Q9). The one exception is a function ALLOW names with its reason,
#    and only spelled `#[allow(clippy::let_underscore_must_use)] let _ =`.
#    A wrapper this scan does not unwrap (`(*self).deliver(`) reads as
#    used; the prints below name the spellings it counted.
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

call = re.compile(r'(?<![\w])(dispatch_now|deliver|dispatch_overlaid_into|request_context_at)\s*\(')
defn = re.compile(r'\bfn\s+$')
fn_start = re.compile(r'^\s*(?:pub(?:\([^)]*\))?\s+)?(?:const\s+)?fn\s+(\w+)')
length = re.compile(r'\.nodes\(\)\.len\(\)')
# M97/T97.9 (R-k-gates-2): read over STATEMENTS, not lines. What precedes a
# call in its statement, once the call's receiver chain (`self.driver.`,
# `pass::`) and any attributes are stripped, decides whether the answer is
# thrown away. These are the spellings that throw it away, by name:
DISCARDS = [
    ("bare call", re.compile(r'^$')),
    ("let _ =", re.compile(r'^let\s+_\s*=$')),
    ("let _: T =", re.compile(r'^let\s+_\s*:[^=]+=$')),
    ("_ =", re.compile(r'^_\s*=$')),
    ("let _name =", re.compile(r'^let\s+(?:mut\s+)?_\w+\s*(?::[^=]+)?=$')),
]
receiver = re.compile(r'(?:[\w:]+(?:!\s*\([^()]*\))?\s*\.\s*|[\w]+::\s*)*$')
attrs = re.compile(r'^(?:#\s*\[[^\]]*\]\s*)+')

def strip_comments(text):
    """Line and block comments become spaces, so offsets and lines hold."""
    out, i, n = [], 0, len(text)
    while i < n:
        if text.startswith("//", i):
            j = text.find("\n", i)
            j = n if j < 0 else j
            out.append(" " * (j - i)); i = j
        elif text.startswith("/*", i):
            j = text.find("*/", i + 2)
            j = n if j < 0 else j + 2
            out.append(re.sub(r"[^\n]", " ", text[i:j])); i = j
        elif text[i] == "'" and re.match(r"'(?:\\.|[^\\'])'", text[i:i + 4]):
            j = text.index("'", i + 2 if text[i + 1] != "\\" else i + 3)
            out.append(text[i:j + 1]); i = j + 1
        elif text[i] == '"':
            j = i + 1
            while j < n and text[j] != '"':
                j += 2 if text[j] == "\\" else 1
            out.append(text[i:j + 1]); i = j + 1
        else:
            out.append(text[i]); i += 1
    return "".join(out)

def close_paren(code, k):
    depth = 0
    for j in range(k, len(code)):
        if code[j] in "([{":
            depth += 1
        elif code[j] in ")]}":
            depth -= 1
            if depth == 0:
                return j
    return len(code) - 1

calls = used = allowed = lens = 0
seen = {name: 0 for name, _ in DISCARDS}
bad = []
for path in sorted(glob.glob("crates/*/src/**/*.rs", recursive=True)):
    text = open(path, encoding="utf-8").read()
    raw = text.split("\n")
    code = strip_comments(text)
    def fn_at(line):
        return next((fn_start.match(raw[k]).group(1) for k in range(line, -1, -1) if fn_start.match(raw[k])), "?")
    if path != "crates/fulgurite/src/pass.rs":
        for m in length.finditer(code):
            line = code.count("\n", 0, m.start())
            lens += 1
            bad.append(f"{path}:{line + 1}: `{fn_at(line)}` reads the consumed set's length as a mark; ask `Consumed::mark` and `taker_since`")
    for m in call.finditer(code):
        if defn.search(code[max(0, m.start() - 40):m.start()]):
            continue
        calls += 1
        line = code.count("\n", 0, m.start())
        # The statement's start: the last `;`, `{` or `}` before the call.
        s0 = max(code.rfind(c, 0, m.start()) for c in ";{}") + 1
        before = receiver.sub("", code[s0:m.start()].strip()).strip()
        explicit = "let_underscore_must_use" in before
        before = attrs.sub("", before).strip()
        before = re.sub(r"\s+", " ", before)
        after = code[close_paren(code, m.end() - 1) + 1:].lstrip()[:1]
        kind = next((name for name, pat in DISCARDS if pat.match(before)), None) if after == ";" else None
        fn = fn_at(line)
        if kind is None:
            used += 1
            continue
        seen[kind] += 1
        # An allowed discard is spelled out: `#[allow(..)] let _ =`, in a
        # function ALLOW names. Any other spelling there is refused, so a
        # second, unexplained discard cannot hide behind the first.
        if f"{path}:{fn}" in ALLOW and kind == "let _ =" and explicit:
            allowed += 1
        else:
            bad.append(f"{path}:{line + 1}: `{fn}` discards what `{m.group(1)}` answered ({kind}); mark what it consumed")

print(f"dispatch-marks: dispatch calls {calls} (answer used {used}, allowed {allowed}), length reads {lens}")
print("dispatch-marks: discard spellings recognised: " + ", ".join(f"`{k}` {v}" for k, v in seen.items()))
for b in bad:
    print(f"dispatch-marks: {b}")
# Positive control: a scan that matched no call would pass the loop.
if calls < 8:
    print(f"dispatch-marks: found {calls} dispatch calls, expected at least 8 -- the scan is blind", file=sys.stderr)
    sys.exit(1)
sys.exit(1 if bad else 0)
PY
