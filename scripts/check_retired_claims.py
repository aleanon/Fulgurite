#!/usr/bin/env python3
"""M96/T96.18 (R-j-style-4): a removed mechanism stays removed from the
comments that describe it.

M26/T26.10 took the live instance out of arena styling: an arena's style row
is built from its template's `SEEDS`, and nothing is probed. The claim that
it was styled "from `probe`" or "from a template instance" survived in
comments three times over: R-h-style-3 (M94/T94.23) and R-i-style-3
(M95/T95.19) each fixed the copy they were shown, and R5 found four more
(arena.rs, hatch.rs). A hand-written sibling list stopped short twice, so the
family is the table below: each row a phrase of a retired mechanism and the
change that retired it, searched in every comment block of every Rust source
under crates/*/src. A block is read as one line, so a phrase broken across
two comment lines is still found.

A history comment that names the old mechanism to say it is gone
("**No template instance.** This built one ...") matches no row: the rows
are the present-tense claims.
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# (pattern, what retired it). Case-insensitive, whitespace-normalised.
RETIRED = [
    (r"styl\w* (by|from|with) (a|the|one) (live )?(probe|template instance)",
     "M26/T26.10: an arena is styled from its template's seeds"),
    (r"from (a|the|one) (live )?(probe|template) instance",
     "M26/T26.10: an arena is styled from its template's seeds"),
    (r"from `probe`", "M26/T26.10: `Arena::ensure` and `ensure_style` take `seeds`"),
    (r"one probe styles", "M26/T26.10: no instance is asked for an arena's style row"),
]

COMMENT = re.compile(r"^\s*//[/!]?\s?(.*)$")


def blocks(text):
    """Consecutive comment lines as (first line number, joined text)."""
    start, parts = None, []
    for n, line in enumerate(text.splitlines(), 1):
        m = COMMENT.match(line)
        if m:
            if start is None:
                start = n
            parts.append(m.group(1))
            continue
        if start is not None:
            yield start, " ".join(parts)
            start, parts = None, []
    if start is not None:
        yield start, " ".join(parts)


def main():
    files = subprocess.run(
        ["git", "ls-files", "crates/*/src/*.rs", "crates/*/src/**/*.rs"],
        cwd=ROOT, capture_output=True, text=True, check=True,
    ).stdout.split()
    files = sorted(set(files))
    pats = [(re.compile(p, re.I), why) for p, why in RETIRED]
    hits = 0
    for f in files:
        text = (ROOT / f).read_text(encoding="utf-8")
        for line, block in blocks(text):
            block = " ".join(block.split())
            for pat, why in pats:
                m = pat.search(block)
                if m:
                    print(f"retired-claims: {f}:{line}: \"{m.group(0)}\" -- a retired mechanism ({why})")
                    hits += 1
    print(f"retired-claims: {len(pats)} retired phrases over {len(files)} Rust sources, "
          f"{hits} present-tense claim(s) of them (bound 0)")
    # Positive control: a table or a file list read as empty would pass.
    if len(pats) < 4 or len(files) < 50:
        print(f"retired-claims: read {len(pats)} phrases and {len(files)} files -- the parse is blind",
              file=sys.stderr)
        return 1
    return 1 if hits else 0


if __name__ == "__main__":
    sys.exit(main())
