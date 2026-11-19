#!/usr/bin/env bash
# M92/T92.99 (R-g-close-30): a padded table is published fitted.
#
# WHY. A wrapper generic over its content cannot name an array of its own
# node count, so it builds its node table and its seed table in arrays of
# a fixed, generous length and slices the used prefix off. A slice taken
# that way keeps the WHOLE array in the binary wherever a pass reads it:
# about 12,600 B of flash for a 15-entry table at a tree's root, before
# M92/T92.91 (docs/results-embedded.md, "Wrapper tables"). T92.91's fix is
# `fulgurite::widget::Fitted`: the wrapper hands its padded slices to the
# `Padded` trait, and publishes `Fitted`'s, which live in an array close
# to their length.
#
# Nothing held a NEW wrapper to that. `scripts/wrapper_tables.sh` measures
# the wrappers a firmware links (a ScrollView, a Card, and a generic
# derived struct), so a wrapper written later that published its padded
# slice would cost a root tree twelve kilobytes unseen.
#
# WHAT. Over the widget crate, the core and the derive:
#
#   1. Every constant of type `&'static [NodeDesc]` or `&'static [Seed]`
#      whose value is sliced off an array (`.split_at(`) sits in an
#      `impl .. Padded for ..` block, or in `Fitted`'s own impl. Anywhere
#      else it is a padded table on its way out, and it is named.
#   2. Every `Padded` impl is read through `Fitted::<..>::NODES` and
#      `Fitted::<..>::SEEDS` in its own file: implementing the trait and
#      then publishing something else is the same defect.
#   3. The setup: at least FITTED_MIN `Padded` impls were found, so a
#      parse that went blind does not pass as "nothing to check".
set -euo pipefail
cd "$(cd "$(dirname "$0")/.." && pwd)"

python3 - <<'PY'
import glob, os, re, sys

sys.path.insert(0, "scripts/lib")
import rustsrc  # noqa: E402

MIN = int(os.environ.get("FITTED_MIN", "15"))
files = sorted(glob.glob("crates/fulgurite-widgets/src/*.rs")
               + glob.glob("crates/fulgurite/src/*.rs")
               + ["crates/fulgurite-macros/src/lib.rs"])

# A slice-typed table constant, up to its `=`. The initializer is read by
# `value_of`: to the `;` that ends the item, so a block with statements in
# it is read whole.
TABLE = re.compile(
    r"const\s+(\w+)\s*:\s*&\s*'static\s*\[\s*(?:[\w:]*::)?(NodeDesc|Seed)\s*\]\s*=")


def value_of(code, start):
    depth = 0
    for k in range(start, len(code)):
        c = code[k]
        if c in "({[":
            depth += 1
        elif c in ")}]":
            depth -= 1
        elif c == ";" and depth == 0:
            return code[start:k]
    return code[start:]

IMPL = re.compile(r"^[ \t]*impl\b[^{;]*\{", re.M)

bad = 0
sliced = in_padded = padded_impls = 0
for path in files:
    code, _ = rustsrc.split(open(path, encoding="utf-8").read())
    impls = [(m.start(), m.end(), " ".join(m.group(0).split())) for m in IMPL.finditer(code)]

    def enclosing(pos):
        """The header of the innermost impl block that contains `pos`."""
        best = None
        for start, end, head in impls:
            if end > pos:
                break
            depth = 1
            for c in code[end:pos]:
                depth += {"{": 1, "}": -1}.get(c, 0)
                if depth == 0:
                    break
            if depth > 0:
                best = head
        return best

    n_padded = sum(1 for _, _, h in impls if re.search(r"\bPadded\s+for\b", h))
    padded_impls += n_padded
    for m in TABLE.finditer(code):
        if ".split_at(" not in re.sub(r"\s+", "", value_of(code, m.end())):
            continue
        sliced += 1
        head = enclosing(m.start()) or ""
        if re.search(r"\bPadded\s+for\b", head) or re.search(r"\bFitted\s*<", head):
            in_padded += 1
            continue
        line = code.count("\n", 0, m.start()) + 1
        print(f"padded table published: {path}:{line}: `{m.group(1)}` is sliced off an array "
              f"outside a `Padded` impl ({head or 'no impl'})")
        bad += 1
    flat = re.sub(r"\s+", "", code)
    for what in ("NODES", "SEEDS"):
        reads = len(re.findall(r"Fitted::<[^;]*?>::" + what + r"\b", flat))
        if reads < n_padded:
            print(f"padded table unread: {path}: {n_padded} `Padded` impls and {reads} "
                  f"`Fitted::<..>::{what}` reads -- a wrapper implements `Padded` and publishes something else")
            bad += 1

print(f"fitted-tables: {len(files)} files, {padded_impls} `Padded` impls (floor {MIN}), "
      f"{sliced} table constants sliced off an array, {in_padded} of them inside a `Padded` impl")
if padded_impls < MIN:
    print(f"fitted-tables: found {padded_impls} `Padded` impls, expected at least {MIN} -- the parse is blind",
          file=sys.stderr)
    sys.exit(1)
if bad:
    print("\nPublish the table through `fulgurite::widget::Fitted`: implement `Padded` with the "
          "sliced arrays,\nand make the constant `Fitted::<Self>::NODES` (or `SEEDS`). "
          "docs/either-reopened.md, \"Fitted tables\".", file=sys.stderr)
    sys.exit(1)
PY
