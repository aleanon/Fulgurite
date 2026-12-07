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
change that retired it, searched in every comment of every Rust source
under crates/*/src, examples/ and fixtures/ (M97/T97.20). A block is read as one line, so a phrase broken across
two comment lines is still found.

**Every comment form, in two readers** (M99/T99.23, R-n-gates-3: this read
only lines that START with `//`, so a trailing `//`, a `/* */` block and a
`#[doc = ..]` attribute each passed with a retired phrase in them):

* comments, through `scripts/lib/rustsrc.py`, the lexer
  `check_doc_identifiers.sh` reads (M43/T43.2): whole-line `//`, `///` and
  `//!` runs (one block per run of consecutive lines), a trailing `//`
  (with the whole-line run after it), and `/* */`, `/** */` and `/*! */`
  blocks, nested ones included. The lexer reads string and char literals,
  so a `//` inside a literal is not a comment;
* doc text that is not a comment -- `#[doc = ..]`, `#![doc = ..]`, a
  `doc = ..` inside `#[cfg_attr(..)]`, and the string literals of a
  `concat!` in one -- through the parsed index (`tools/source-index`,
  syn), from `tools/source-index/tests/retired_claims.rs` in `just scans`,
  which hands each attribute's text to this script's `--blocks FILE` mode,
  so the table below is the only one. A doc a macro builds from anything
  but literals (`stringify!`, `include_str!`, a `macro_rules!` body) is not
  read by either.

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

sys.path.insert(0, str(ROOT / "scripts" / "lib"))
import rustsrc  # noqa: E402


def blocks(text):
    """Every comment as (first line number, text): a run of whole-line
    comments on consecutive lines (after a trailing one, which starts a run)
    is one block; a `/* */` comment is one block, its `*` margins dropped."""
    out = []
    run, start, last = [], None, None
    for line, kind, body in rustsrc.split(text)[1]:
        if kind == "block":
            if run:
                out.append((start, " ".join(run)))
                run = []
            body = body[1:] if body[:1] in ("*", "!") else body
            body = " ".join(re.sub(r"^\s*\*(?!/)", "", ln) for ln in body.split("\n"))
            out.append((line, body))
            continue
        body = body[1:] if body[:1] in ("/", "!") else body
        if run and kind == "line" and line == last + 1:
            run.append(body)
        else:
            if run:
                out.append((start, " ".join(run)))
            run, start = [body], line
        last = line
    if run:
        out.append((start, " ".join(run)))
    return out


def search(pats, f, blocks_of):
    hits = 0
    for line, block in blocks_of:
        block = " ".join(block.split())
        for pat, why in pats:
            m = pat.search(block)
            if m:
                print(f"retired-claims: {f}:{line}: \"{m.group(0)}\" -- a retired mechanism ({why})")
                hits += 1
    return hits


def files():
    # M97/T97.20: examples and fixtures teach as much as the crates do;
    # R-k-gpu-3's claim lived in `examples/glasswall`, which this did not read.
    out = subprocess.run(
        ["git", "ls-files", "crates/*/src/*.rs", "crates/*/src/**/*.rs",
         "examples/*.rs", "examples/**/*.rs", "fixtures/**/*.rs"],
        cwd=ROOT, capture_output=True, text=True, check=True,
    ).stdout.split()
    return sorted(set(out))


def main():
    pats = [(re.compile(p, re.I), why) for p, why in RETIRED]
    # `--list`: the files read, for the index's half to read the same set.
    if sys.argv[1:] == ["--list"]:
        print("\n".join(files()))
        return 0
    # `--selftest`: both directions of the lexer half on canned source. A
    # case that must stay green cannot be a plant (the runner scores a
    # plant that stays green as a failure), so the literal is here.
    if sys.argv[1:] == ["--selftest"]:
        canned = (
            'fn a() { let s = "// styled from a probe"; let c = \'/\'; }\n'   # 1: a literal, not a comment
            'fn b() {} // styled from a probe\n'                              # 2: trailing
            '/* styled from a probe */\n'                                    # 3: block
            '/* outer /* styled from a probe */ still outer */\n'           # 4: nested block
            '/// styled from a\n'                                            # 5: a run of
            '/// probe, across two lines\n'                                  # 6: doc lines
            '/** styled\n * from a probe */\n'                               # 7: a doc block, margins
            'fn c() { let r = r#"/* styled from a probe */"#; }\n'         # 9: a raw literal
        )
        got = sorted(line for line, block in blocks(canned) if pats[0][0].search(" ".join(block.split())))
        want = [2, 3, 4, 5, 7]
        print(f"retired-claims selftest: phrase found at canned lines {got}, want {want} "
              f"(1 and 9 are string literals, not comments)")
        return 0 if got == want else 1
    # `--blocks FILE`: the index's half (tools/source-index/tests/
    # retired_claims.rs) -- each line `path<TAB>line<TAB>text` of doc text
    # that is not a comment, judged by the same table.
    if len(sys.argv) == 3 and sys.argv[1] == "--blocks":
        rows = [ln.split("\t", 2) for ln in open(sys.argv[2], encoding="utf-8").read().splitlines() if ln]
        hits = 0
        for f, line, text in rows:
            hits += search(pats, f, [(int(line), text.replace("\\n", " "))])
        print(f"retired-claims: {len(pats)} retired phrases over {len(rows)} doc attribute(s) the index read, "
              f"{hits} present-tense claim(s) of them (bound 0)")
        return 1 if hits else 0
    fs = files()
    hits = nblocks = 0
    for f in fs:
        bs = blocks((ROOT / f).read_text(encoding="utf-8"))
        nblocks += len(bs)
        hits += search(pats, f, bs)
    dirs = sorted({f.split("/")[0] for f in fs})
    print(f"retired-claims: {len(pats)} retired phrases over {nblocks} comments in {len(fs)} Rust sources "
          f"({', '.join(dirs)}), {hits} present-tense claim(s) of them (bound 0)")
    # Positive control: a table or a file list read as empty would pass.
    if len(pats) < 7 or len(fs) < 50 or dirs != ["crates", "examples", "fixtures"]:
        print(f"retired-claims: read {len(pats)} phrases and {len(fs)} files -- the parse is blind",
              file=sys.stderr)
        return 1
    return 1 if hits else 0


if __name__ == "__main__":
    sys.exit(main())
