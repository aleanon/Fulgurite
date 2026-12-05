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
under crates/*/src, examples/ and fixtures/ (M97/T97.20). A block is read as one line, so a phrase broken across
two comment lines is still found.

A history comment that names the old mechanism to say it is gone
("**No template instance.** This built one ...") matches no row: the rows
are the present-tense claims.

**What it holds is its phrases, not the idea.** M97/T97.20's rows for the
GPU image-atlas limit (R-k-gpu-3) read three spellings: "atlases images
into a N", "larger/bigger/wider/taller than the (image) atlas ... refused /
vanishes / missing / not drawn / dropped", and "refuses/drops/vanishes
anything/an image larger ... atlas / N px". A claim worded outside those
passes; its plants (scripts/selftest/plants/static/retired-claims-*) are
the reconstructed glasswall comment and a hand-written variant in a
fixture, in the second and third spellings.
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
    # M97/T97.20 (R-k-gpu-3): the GPU's image atlas grows to hold an image
    # up to the device's limit (M91/T91.66); "larger than the atlas is not
    # drawn" is retired. The atlas's starting size (1024²) is still true
    # and matches no row: the rows are the refusal.
    (r"atlas(es)? images into a \d+",
     "M91/T91.66: the image atlas grows to hold one image, up to the device's limit"),
    (r"(larger|bigger|wider|taller) than (the |its |a )?(gpu'?s? )?(image )?atlas[^.;:]{0,80}"
     r"(refus|vanish|missing|not drawn|draws nothing|drop|lost)",
     "M91/T91.66: the image atlas grows to hold one image, up to the device's limit"),
    (r"(refus\w*|drops?|vanish\w*|loses?)\W{0,2} (anything|any image|an image|images?|it) "
     r"(larger|bigger|wider|taller|over \d+)[^.;]{0,40}(atlas|\d+ ?px)",
     "M91/T91.66: the image atlas grows to hold one image, up to the device's limit"),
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
    # M97/T97.20: examples and fixtures teach as much as the crates do;
    # R-k-gpu-3's claim lived in `examples/glasswall`, which this did not read.
    files = subprocess.run(
        ["git", "ls-files", "crates/*/src/*.rs", "crates/*/src/**/*.rs",
         "examples/*.rs", "examples/**/*.rs", "fixtures/**/*.rs"],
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
    dirs = sorted({f.split("/")[0] for f in files})
    print(f"retired-claims: {len(pats)} retired phrases over {len(files)} Rust sources "
          f"({', '.join(dirs)}), {hits} present-tense claim(s) of them (bound 0)")
    # Positive control: a table or a file list read as empty would pass.
    if len(pats) < 7 or len(files) < 50 or dirs != ["crates", "examples", "fixtures"]:
        print(f"retired-claims: read {len(pats)} phrases and {len(files)} files -- the parse is blind",
              file=sys.stderr)
        return 1
    return 1 if hits else 0


if __name__ == "__main__":
    sys.exit(main())
