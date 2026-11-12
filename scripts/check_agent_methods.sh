#!/usr/bin/env bash
# M48/T48.14 (R13-F11): the documented method set is the built one.
#
# Extracts every method-name string literal ("ui.x", "input.x", "app.x")
# that the agent's dispatch answers -- `crates/fulgurite-agent/src/lib.rs`
# (`dispatch`, `dispatch_input`, `handle`, `handle_input`) and the window's
# `answer_agent` (`crates/fulgurite-winit/src/lib.rs`) -- and diffs the
# set against the backticked names in the skill's "Methods that exist"
# paragraph and in `book/src/agent.md`. Either list non-empty fails.
set -euo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"

skill=.claude/skills/verifying-apps/SKILL.md
book=book/src/agent.md
name='(ui|input|app)\.[A-Za-z]+'

code=$( { sed -E 's@//.*$@@' crates/fulgurite-agent/src/lib.rs; \
          sed -E 's@//.*$@@' crates/fulgurite-winit/src/lib.rs; } \
        | grep -oE "\"$name\"" | tr -d '"' | sort -u)
# The skill's paragraph: from its bold heading to the next blank line.
skill_set=$(awk '/\*\*Methods that exist\*\*/{on=1} on&&/^$/{exit} on' "$skill" \
        | grep -oE "\`$name\`" | tr -d '`' | sort -u)
book_set=$(grep -oE "\`$name\`" "$book" | tr -d '`' | sort -u)

fail=0
report() { # label, documented set
    local missing extra
    missing=$(comm -23 <(echo "$code") <(echo "$2") | paste -sd, -)
    extra=$(comm -13 <(echo "$code") <(echo "$2") | paste -sd, -)
    echo "agent-methods: $1: missing: [${missing}], extra: [${extra}]"
    if [ -n "$missing$extra" ]; then fail=1; fi
}
echo "agent-methods: code $(echo "$code" | wc -l) methods, skill $(echo "$skill_set" | grep -c . || true), book $(echo "$book_set" | grep -c . || true)"
report skill "$skill_set"
report book "$book_set"

# THE SELECTOR TABLE TOO (M91, R-l-27). The book's `| term | matches |`
# table listed six terms while `parse_selector` took eight: `%k` (M24)
# and `~=text` (M27) were never added, and nothing compared them. Every
# sigil the parser strips -- each `raw.strip_prefix(..)` in
# `parse_selector` -- must open a term in the table's first column. The
# longest sigil wins, so `~text` does not stand in for `~=text`.
python3 - "$book" <<'PY' || fail=1
import re, sys
src = open("crates/fulgurite-agent/src/lib.rs", encoding="utf-8").read()
body = src[src.index("fn parse_selector("):]
body = body[:body.index("\nfn ", 1)]
sigils = sorted(set(re.findall(r"""raw\.strip_prefix\(['"]([^'"]+)['"]\)""", body)), key=len, reverse=True)
terms, inside = [], False
for line in open(sys.argv[1], encoding="utf-8"):
    if re.match(r"^\|\s*term\s*\|\s*matches\s*\|", line):
        inside = True
        continue
    if inside and not line.startswith("|"):
        break
    if inside:
        terms += re.findall(r"`([^`]+)`", line.split("|")[1])
def sigil_of(term):
    return next((s for s in sigils if term.startswith(s)), None)
have = {sigil_of(w) for t in terms for w in t.split()}
missing = [s for s in sorted(sigils) if s not in have]
print(f"agent-methods: selector sigils: parser {len(sigils)} ({' '.join(sorted(sigils))}), "
      f"book table terms {len(terms)}, missing: [{', '.join(missing)}]")
if len(sigils) < 4:
    print(f"agent-methods: only {len(sigils)} sigils extracted -- the extractor lost parse_selector", file=sys.stderr)
    sys.exit(1)
sys.exit(1 if missing else 0)
PY
if [ "$fail" -ne 0 ]; then
    echo "agent-methods: the documented surface is not the built one -- fix the skill or the book (or the code)" >&2
    exit 1
fi
